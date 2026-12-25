#include <stdint.h>
#include <stdio.h>

#define MAX_NODES 10000
#define NUM_FRAMES 20
#define DISP_BLOCK 0
#define DISP_FLEX_ROW 1
#define DISP_FLEX_COL 2
#define FNV_OFFSET 14695981039346656037ULL
#define FNV_PRIME  1099511628211ULL

static int32_t g_parent[MAX_NODES];
static int32_t g_first_child[MAX_NODES];
static int32_t g_last_child[MAX_NODES];
static int32_t g_next_sib[MAX_NODES];
static int32_t g_display[MAX_NODES];
static int32_t g_pref_w[MAX_NODES];
static int32_t g_pref_h[MAX_NODES];
static int32_t g_min_w[MAX_NODES];
static int32_t g_max_w[MAX_NODES];
static int32_t g_flex_grow[MAX_NODES];
static int32_t g_pad[MAX_NODES];
static int32_t g_margin[MAX_NODES];
static int32_t g_x[MAX_NODES];
static int32_t g_y[MAX_NODES];
static int32_t g_w[MAX_NODES];
static int32_t g_h[MAX_NODES];
static uint8_t g_dirty[MAX_NODES];
static int32_t g_order[MAX_NODES];
static int32_t g_stack[MAX_NODES];
static int32_t g_node_count;

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * FNV_PRIME;
}

static int32_t add_node(int32_t parent, int32_t display, int32_t pw, int32_t ph,
                        int32_t flex_grow, int32_t pad, int32_t margin) {
    int32_t id = g_node_count++;
    g_parent[id] = parent;
    g_first_child[id] = -1;
    g_last_child[id] = -1;
    g_next_sib[id] = -1;
    g_display[id] = display;
    g_pref_w[id] = pw;
    g_pref_h[id] = ph;
    g_min_w[id] = pw / 2;
    g_max_w[id] = pw * 3 + 64;
    g_flex_grow[id] = flex_grow;
    g_pad[id] = pad;
    g_margin[id] = margin;
    g_x[id] = 0;
    g_y[id] = 0;
    g_w[id] = pw;
    g_h[id] = ph;
    g_dirty[id] = 1;
    if (parent >= 0) {
        if (g_first_child[parent] < 0) {
            g_first_child[parent] = id;
        } else {
            g_next_sib[g_last_child[parent]] = id;
        }
        g_last_child[parent] = id;
    }
    return id;
}

static void build_tree(void) {
    uint32_t rng = 0x9E3779B9u;
    g_node_count = 0;
    int32_t root = add_node(-1, DISP_FLEX_COL, 1280, 720, 0, 8, 0);
    for (int32_t s = 0; s < 20 && g_node_count < MAX_NODES; s++) {
        uint32_t rs = lcg_next(&rng) >> 16;
        int32_t sec = add_node(root, DISP_FLEX_COL, 1264, 120, 1, 6, 4);
        for (int32_t r = 0; r < 10 && g_node_count < MAX_NODES; r++) {
            uint32_t rr = lcg_next(&rng) >> 16;
            int32_t rdisp = ((rr & 1u) == 0u) ? DISP_FLEX_ROW : DISP_BLOCK;
            int32_t row = add_node(sec, rdisp, 1240, 48, 1, 4, 2);
            int32_t cards = 6;
            for (int32_t c = 0; c < cards && g_node_count < MAX_NODES; c++) {
                uint32_t rc = lcg_next(&rng) >> 16;
                int32_t card = add_node(row, DISP_FLEX_COL, 180 + (int32_t)(rc & 63u), 36, 1 + (int32_t)(rc & 3u), 4, 2);
                int32_t leaves = 7;
                for (int32_t l = 0; l < leaves && g_node_count < MAX_NODES; l++) {
                    uint32_t rl = lcg_next(&rng) >> 16;
                    add_node(card, DISP_BLOCK, 40 + (int32_t)(rl & 127u), 16 + (int32_t)(rl & 15u), (int32_t)(rl & 1u), 2, 1);
                }
            }
        }
        (void)rs;
    }
    while (g_node_count < MAX_NODES) {
        uint32_t rl = lcg_next(&rng) >> 16;
        add_node(root, DISP_BLOCK, 64 + (int32_t)(rl & 63u), 20, 0, 2, 1);
    }
}

static inline int32_t clamp_i32(int32_t v, int32_t lo, int32_t hi) {
    if (v < lo) return lo;
    if (v > hi) return hi;
    return v;
}

static int32_t collect_dirty_preorder(int32_t root) {
    int32_t sp = 0;
    int32_t n = 0;
    if (!g_dirty[root]) return 0;
    g_stack[sp++] = root;
    while (sp > 0) {
        int32_t u = g_stack[--sp];
        g_order[n++] = u;
        for (int32_t c = g_first_child[u]; c >= 0; c = g_next_sib[c]) {
            if (g_dirty[c]) {
                g_stack[sp++] = c;
            }
        }
    }
    return n;
}

static void layout_dirty_pass(void) {
    int32_t n = collect_dirty_preorder(0);
    // Bottom-up intrinsic measure on dirty nodes
    for (int32_t i = n - 1; i >= 0; i--) {
        int32_t u = g_order[i];
        int32_t fc = g_first_child[u];
        if (fc < 0) {
            g_w[u] = clamp_i32(g_pref_w[u], g_min_w[u], g_max_w[u]);
            g_h[u] = g_pref_h[u];
            continue;
        }
        int32_t pad2 = g_pad[u] * 2;
        int32_t disp = g_display[u];
        int32_t sum_w = 0;
        int32_t max_w = 0;
        int32_t sum_h = 0;
        int32_t max_h = 0;
        for (int32_t c = fc; c >= 0; c = g_next_sib[c]) {
            int32_t m2 = g_margin[c] * 2;
            int32_t cw = g_w[c] + m2;
            int32_t ch = g_h[c] + m2;
            sum_w += cw;
            if (cw > max_w) max_w = cw;
            sum_h += ch;
            if (ch > max_h) max_h = ch;
        }
        if (disp == DISP_FLEX_ROW) {
            g_w[u] = clamp_i32(sum_w + pad2, g_min_w[u], g_max_w[u]);
            g_h[u] = max_h + pad2;
        } else {
            g_w[u] = clamp_i32(max_w + pad2, g_min_w[u], g_max_w[u]);
            g_h[u] = sum_h + pad2;
        }
    }
    // Top-down placement and flex distribution
    for (int32_t i = 0; i < n; i++) {
        int32_t u = g_order[i];
        int32_t fc = g_first_child[u];
        if (fc < 0) {
            g_dirty[u] = 0;
            continue;
        }
        int32_t pad = g_pad[u];
        int32_t inner_x = g_x[u] + pad;
        int32_t inner_y = g_y[u] + pad;
        int32_t inner_w = g_w[u] - pad * 2;
        int32_t inner_h = g_h[u] - pad * 2;
        if (inner_w < 0) inner_w = 0;
        if (inner_h < 0) inner_h = 0;
        int32_t disp = g_display[u];

        if (disp == DISP_FLEX_ROW) {
            int32_t total_grow = 0;
            int32_t used_w = 0;
            for (int32_t c = fc; c >= 0; c = g_next_sib[c]) {
                used_w += g_w[c] + g_margin[c] * 2;
                total_grow += g_flex_grow[c];
            }
            int32_t remain = inner_w - used_w;
            int32_t cx = inner_x;
            for (int32_t c = fc; c >= 0; c = g_next_sib[c]) {
                int32_t m = g_margin[c];
                int32_t grow_add = 0;
                if (remain > 0 && total_grow > 0 && g_flex_grow[c] > 0) {
                    grow_add = (remain * g_flex_grow[c]) / total_grow;
                }
                g_x[c] = cx + m;
                g_y[c] = inner_y + m;
                g_w[c] = clamp_i32(g_w[c] + grow_add, g_min_w[c], g_max_w[c]);
                cx += g_w[c] + m * 2;
            }
        } else {
            int32_t total_grow = 0;
            int32_t used_h = 0;
            for (int32_t c = fc; c >= 0; c = g_next_sib[c]) {
                used_h += g_h[c] + g_margin[c] * 2;
                total_grow += g_flex_grow[c];
            }
            int32_t remain = inner_h - used_h;
            int32_t cy = inner_y;
            for (int32_t c = fc; c >= 0; c = g_next_sib[c]) {
                int32_t m = g_margin[c];
                int32_t grow_add = 0;
                if (remain > 0 && total_grow > 0 && g_flex_grow[c] > 0 && disp == DISP_FLEX_COL) {
                    grow_add = (remain * g_flex_grow[c]) / total_grow;
                }
                g_x[c] = inner_x + m;
                g_y[c] = cy + m;
                g_h[c] = g_h[c] + grow_add;
                if (g_w[c] > inner_w - m * 2 && inner_w > m * 2) {
                    g_w[c] = inner_w - m * 2;
                }
                cy += g_h[c] + m * 2;
            }
        }
        g_dirty[u] = 0;
    }
}

static void mark_dirty_up(int32_t id) {
    int32_t cur = id;
    while (cur >= 0 && !g_dirty[cur]) {
        g_dirty[cur] = 1;
        cur = g_parent[cur];
    }
}

int main(void) {
    build_tree();
    uint32_t rng = 0xDEADBEEFu;
    uint64_t chk = FNV_OFFSET;
    for (int32_t frame = 0; frame < NUM_FRAMES; frame++) {
        if (frame > 0) {
            for (int32_t m = 0; m < 500; m++) {
                uint32_t r = lcg_next(&rng) >> 16;
                int32_t id = (int32_t)(r % (uint32_t)g_node_count);
                g_pref_w[id] = 32 + (int32_t)((r >> 3) & 255u);
                g_pref_h[id] = 12 + (int32_t)((r >> 6) & 63u);
                mark_dirty_up(id);
            }
        }
        layout_dirty_pass();
        uint64_t fh = FNV_OFFSET;
        for (int32_t i = 0; i < g_node_count; i++) {
            uint64_t pack = ((uint64_t)(uint32_t)g_x[i])
                          ^ (((uint64_t)(uint32_t)g_y[i]) << 16)
                          ^ (((uint64_t)(uint32_t)g_w[i]) << 32)
                          ^ (((uint64_t)(uint32_t)g_h[i]) << 48);
            fh = fnv_mix(fh, pack);
        }
        chk = fnv_mix(chk, fh);
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
