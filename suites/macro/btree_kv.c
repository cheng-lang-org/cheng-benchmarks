#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t mbb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

typedef struct {
    int64_t keys[16];
    uint64_t vals[16];
    int32_t children[16];
    int32_t n;
    bool is_leaf;
} BTreeNode;

typedef struct {
    BTreeNode nodes[512];
    int32_t node_count;
    int32_t root;
} BTree;

static int32_t mbb_alloc_node(BTree *tree, bool is_leaf) {
    if (tree->node_count >= 512) return -1;
    int32_t idx = tree->node_count++;
    tree->nodes[idx].n = 0;
    tree->nodes[idx].is_leaf = is_leaf;
    for (int32_t i = 0; i < 16; i++) {
        tree->nodes[idx].keys[i] = 0;
        tree->nodes[idx].vals[i] = 0;
        tree->nodes[idx].children[i] = -1;
    }
    return idx;
}

static void mbb_init(BTree *tree) {
    tree->node_count = 0;
    tree->root = mbb_alloc_node(tree, true);
}

static uint64_t mbb_search(const BTree *tree, int64_t key, bool *found) {
    *found = false;
    int32_t cur = tree->root;
    while (cur >= 0) {
        int32_t n = tree->nodes[cur].n;
        int32_t i = 0;
        while (i < n && key > tree->nodes[cur].keys[i]) i++;
        if (i < n && key == tree->nodes[cur].keys[i]) {
            *found = true;
            return tree->nodes[cur].vals[i];
        }
        if (tree->nodes[cur].is_leaf) return 0;
        cur = tree->nodes[cur].children[i];
    }
    return 0;
}

static bool mbb_update(BTree *tree, int64_t key, uint64_t val) {
    int32_t cur = tree->root;
    while (cur >= 0) {
        int32_t n = tree->nodes[cur].n;
        int32_t i = 0;
        while (i < n && key > tree->nodes[cur].keys[i]) i++;
        if (i < n && key == tree->nodes[cur].keys[i]) {
            tree->nodes[cur].vals[i] = val;
            return true;
        }
        if (tree->nodes[cur].is_leaf) return false;
        cur = tree->nodes[cur].children[i];
    }
    return false;
}

static void mbb_split_child(BTree *tree, int32_t x_idx, int32_t i) {
    int32_t y_idx = tree->nodes[x_idx].children[i];
    int32_t z_idx = mbb_alloc_node(tree, tree->nodes[y_idx].is_leaf);
    if (z_idx < 0) return;
    tree->nodes[z_idx].n = 7;
    for (int32_t j = 0; j < 7; j++) {
        tree->nodes[z_idx].keys[j] = tree->nodes[y_idx].keys[j + 8];
        tree->nodes[z_idx].vals[j] = tree->nodes[y_idx].vals[j + 8];
    }
    if (!tree->nodes[y_idx].is_leaf) {
        for (int32_t j = 0; j < 8; j++) {
            tree->nodes[z_idx].children[j] = tree->nodes[y_idx].children[j + 8];
        }
    }
    tree->nodes[y_idx].n = 7;
    for (int32_t j = tree->nodes[x_idx].n; j >= i + 1; j--) {
        tree->nodes[x_idx].children[j + 1] = tree->nodes[x_idx].children[j];
    }
    tree->nodes[x_idx].children[i + 1] = z_idx;
    for (int32_t j = tree->nodes[x_idx].n - 1; j >= i; j--) {
        tree->nodes[x_idx].keys[j + 1] = tree->nodes[x_idx].keys[j];
        tree->nodes[x_idx].vals[j + 1] = tree->nodes[x_idx].vals[j];
    }
    tree->nodes[x_idx].keys[i] = tree->nodes[y_idx].keys[7];
    tree->nodes[x_idx].vals[i] = tree->nodes[y_idx].vals[7];
    tree->nodes[x_idx].n++;
}

static void mbb_insert(BTree *tree, int64_t key, uint64_t val) {
    if (mbb_update(tree, key, val)) return;
    int32_t r = tree->root;
    if (tree->nodes[r].n == 15) {
        int32_t s = mbb_alloc_node(tree, false);
        if (s < 0) return;
        tree->root = s;
        tree->nodes[s].children[0] = r;
        mbb_split_child(tree, s, 0);
    }
    int32_t cur = tree->root;
    while (true) {
        if (tree->nodes[cur].is_leaf) {
            int32_t i = tree->nodes[cur].n - 1;
            while (i >= 0 && key < tree->nodes[cur].keys[i]) {
                tree->nodes[cur].keys[i + 1] = tree->nodes[cur].keys[i];
                tree->nodes[cur].vals[i + 1] = tree->nodes[cur].vals[i];
                i--;
            }
            tree->nodes[cur].keys[i + 1] = key;
            tree->nodes[cur].vals[i + 1] = val;
            tree->nodes[cur].n++;
            return;
        }
        int32_t i = tree->nodes[cur].n - 1;
        while (i >= 0 && key < tree->nodes[cur].keys[i]) i--;
        i++;
        int32_t ch = tree->nodes[cur].children[i];
        if (tree->nodes[ch].n == 15) {
            mbb_split_child(tree, cur, i);
            if (key > tree->nodes[cur].keys[i]) i++;
        }
        cur = tree->nodes[cur].children[i];
    }
}

static uint64_t mbb_range_scan(const BTree *tree, int64_t lo, int64_t hi) {
    int32_t stk_node[16];
    int32_t stk_idx[16];
    int32_t sp = 1;
    stk_node[0] = tree->root;
    stk_idx[0] = 0;
    uint64_t h = 14695981039346656037ULL;
    while (sp > 0) {
        int32_t nd = stk_node[sp - 1];
        int32_t idx = stk_idx[sp - 1];
        if (nd < 0) { sp--; continue; }
        int32_t n = tree->nodes[nd].n;
        if (idx > n) { sp--; continue; }
        if (idx < n) {
            int64_t k = tree->nodes[nd].keys[idx];
            if (!tree->nodes[nd].is_leaf && k >= lo) {
                int32_t ch = tree->nodes[nd].children[idx];
                stk_idx[sp - 1] = idx + 1;
                if (k >= lo && k <= hi) {
                    h = (h ^ (uint64_t)k ^ tree->nodes[nd].vals[idx]) * 1099511628211ULL;
                }
                if (ch >= 0 && sp < 16) {
                    stk_node[sp] = ch;
                    stk_idx[sp] = 0;
                    sp++;
                }
            } else {
                stk_idx[sp - 1] = idx + 1;
                if (k >= lo && k <= hi) {
                    h = (h ^ (uint64_t)k ^ tree->nodes[nd].vals[idx]) * 1099511628211ULL;
                }
            }
        } else {
            sp--;
            if (!tree->nodes[nd].is_leaf) {
                int32_t ch = tree->nodes[nd].children[n];
                if (ch >= 0 && (n == 0 || tree->nodes[nd].keys[n - 1] <= hi)) {
                    if (sp < 16) {
                        stk_node[sp] = ch;
                        stk_idx[sp] = 0;
                        sp++;
                    }
                }
            }
        }
    }
    return h;
}

int main(void) {
    static BTree tree;
    const int32_t rounds = 20;
    uint64_t chk = 0;
    uint64_t t0 = mbb_mono_ns();
    for (int32_t r = 0; r < rounds; r++) {
        mbb_init(&tree);
        uint32_t s = 0x9E3779B9U + (uint32_t)(r * 1337);
        for (int32_t i = 0; i < 1800; i++) {
            s = s * 1664525U + 1013904223U;
            int64_t k = (int64_t)((s >> 16) & 4095U);
            uint64_t v = (uint64_t)s * 2654435761ULL + (uint64_t)i;
            mbb_insert(&tree, k, v);
        }
        for (int32_t i = 0; i < 1200; i++) {
            s = s * 1664525U + 1013904223U;
            int64_t k = (int64_t)((s >> 16) & 4095U);
            bool found = false;
            uint64_t v = mbb_search(&tree, k, &found);
            if (found) chk ^= v;
            else chk ^= (uint64_t)(k + 1);
        }
        for (int32_t i = 0; i < 600; i++) {
            s = s * 1664525U + 1013904223U;
            int64_t k = (int64_t)((s >> 16) & 4095U);
            uint64_t v = (uint64_t)s ^ (uint64_t)(i * 31);
            mbb_insert(&tree, k, v);
        }
        for (int32_t i = 0; i < 20; i++) {
            int64_t lo = (int64_t)((i * 193 + r * 37) & 2047);
            chk ^= mbb_range_scan(&tree, lo, lo + 300);
        }
    }
    uint64_t dt = mbb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
