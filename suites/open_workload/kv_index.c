#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define MAX_CAP 65536
#define KEY_STRIDE 16
#define MAX_KEYS 16384
#define NUM_OPS 120000
#define FNV_OFFSET 14695981039346656037ULL
#define FNV_PRIME  1099511628211ULL

static uint8_t g_key_pool[MAX_KEYS * KEY_STRIDE];
static uint8_t g_state[MAX_CAP];   // 0=empty, 1=occupied, 2=tombstone
static uint64_t g_hash[MAX_CAP];
static int32_t g_key_id[MAX_CAP];
static int64_t g_val[MAX_CAP];

static uint64_t g_new_hash[MAX_CAP];
static int32_t g_new_key_id[MAX_CAP];
static int64_t g_new_val[MAX_CAP];
static uint8_t g_new_state[MAX_CAP];

static int32_t g_cap;
static int32_t g_used;
static int32_t g_tombs;

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * FNV_PRIME;
}

static void init_keys(void) {
    uint32_t rng = 0xCAFEBABEu;
    for (int32_t k = 0; k < MAX_KEYS; k++) {
        int32_t base = k * KEY_STRIDE;
        g_key_pool[base + 0] = 'k';
        g_key_pool[base + 1] = 'e';
        g_key_pool[base + 2] = 'y';
        g_key_pool[base + 3] = '_';
        uint32_t v = (uint32_t)k;
        for (int32_t d = 0; d < 6; d++) {
            uint32_t q = v / 10u;
            g_key_pool[base + 9 - d] = (uint8_t)('0' + (v - q * 10u));
            v = q;
        }
        uint32_t r = lcg_next(&rng);
        for (int32_t j = 10; j < KEY_STRIDE; j++) {
            g_key_pool[base + j] = (uint8_t)('a' + ((r >> ((j - 10) * 4)) & 15u));
        }
    }
}

static inline uint64_t hash_key(int32_t kid) {
    int32_t base = kid * KEY_STRIDE;
    uint64_t h = FNV_OFFSET;
    for (int32_t j = 0; j < KEY_STRIDE; j++) {
        h = (h ^ (uint64_t)g_key_pool[base + j]) * FNV_PRIME;
    }
    return h;
}

static inline int32_t keys_eq(int32_t a, int32_t b) {
    int32_t ba = a * KEY_STRIDE;
    int32_t bb = b * KEY_STRIDE;
    for (int32_t j = 0; j < KEY_STRIDE; j++) {
        if (g_key_pool[ba + j] != g_key_pool[bb + j]) return 0;
    }
    return 1;
}

static void rehash(int32_t new_cap) {
    if (new_cap > MAX_CAP) new_cap = MAX_CAP;
    for (int32_t i = 0; i < new_cap; i++) {
        g_new_state[i] = 0;
    }
    int32_t mask = new_cap - 1;
    int32_t moved = 0;
    for (int32_t i = 0; i < g_cap; i++) {
        if (g_state[i] == 1) {
            int32_t slot = (int32_t)(g_hash[i] & (uint64_t)mask);
            while (g_new_state[slot] == 1) {
                slot = (slot + 1) & mask;
            }
            g_new_state[slot] = 1;
            g_new_hash[slot] = g_hash[i];
            g_new_key_id[slot] = g_key_id[i];
            g_new_val[slot] = g_val[i];
            moved++;
        }
    }
    for (int32_t i = 0; i < new_cap; i++) {
        g_state[i] = g_new_state[i];
        g_hash[i] = g_new_hash[i];
        g_key_id[i] = g_new_key_id[i];
        g_val[i] = g_new_val[i];
    }
    g_cap = new_cap;
    g_used = moved;
    g_tombs = 0;
}

static void map_put(int32_t kid, uint64_t h, int64_t val) {
    if ((g_used + g_tombs) * 10 >= g_cap * 7) {
        int32_t next_cap = g_used * 2 >= g_cap ? g_cap * 2 : g_cap;
        if (next_cap > MAX_CAP) next_cap = MAX_CAP;
        rehash(next_cap);
    }
    int32_t mask = g_cap - 1;
    int32_t slot = (int32_t)(h & (uint64_t)mask);
    int32_t first_tomb = -1;
    for (int32_t probes = 0; probes < g_cap; probes++) {
        uint8_t st = g_state[slot];
        if (st == 0) {
            int32_t dst = first_tomb >= 0 ? first_tomb : slot;
            if (first_tomb >= 0) g_tombs--;
            g_state[dst] = 1;
            g_hash[dst] = h;
            g_key_id[dst] = kid;
            g_val[dst] = val;
            g_used++;
            return;
        } else if (st == 2) {
            if (first_tomb < 0) first_tomb = slot;
        } else if (g_hash[slot] == h && keys_eq(g_key_id[slot], kid)) {
            g_val[slot] = val;
            return;
        }
        slot = (slot + 1) & mask;
    }
}

static int32_t map_get(int32_t kid, uint64_t h, int64_t *out_val) {
    int32_t mask = g_cap - 1;
    int32_t slot = (int32_t)(h & (uint64_t)mask);
    for (int32_t probes = 0; probes < g_cap; probes++) {
        uint8_t st = g_state[slot];
        if (st == 0) return 0;
        if (st == 1 && g_hash[slot] == h && keys_eq(g_key_id[slot], kid)) {
            *out_val = g_val[slot];
            return 1;
        }
        slot = (slot + 1) & mask;
    }
    return 0;
}

static int32_t map_del(int32_t kid, uint64_t h) {
    int32_t mask = g_cap - 1;
    int32_t slot = (int32_t)(h & (uint64_t)mask);
    for (int32_t probes = 0; probes < g_cap; probes++) {
        uint8_t st = g_state[slot];
        if (st == 0) return 0;
        if (st == 1 && g_hash[slot] == h && keys_eq(g_key_id[slot], kid)) {
            g_state[slot] = 2;
            g_used--;
            g_tombs++;
            return 1;
        }
        slot = (slot + 1) & mask;
    }
    return 0;
}

int main(void) {
    init_keys();
    g_cap = 1024;
    g_used = 0;
    g_tombs = 0;
    for (int32_t i = 0; i < MAX_CAP; i++) g_state[i] = 0;

    uint32_t rng = 0x2468ACE1u;
    uint64_t hits = 0;
    uint64_t misses = 0;
    uint64_t dels = 0;
    uint64_t chk = FNV_OFFSET;

    for (int32_t op = 0; op < NUM_OPS; op++) {
        uint32_t r1 = lcg_next(&rng) >> 16;
        uint32_t r2 = lcg_next(&rng) >> 16;
        int32_t kid = (int32_t)(r1 & (MAX_KEYS - 1));
        uint64_t h = hash_key(kid);
        int32_t kind = (int32_t)(r2 % 10u);
        if (kind < 4) {
            map_put(kid, h, (int64_t)(op * 7 + kid));
        } else if (kind < 8) {
            int64_t v = 0;
            if (map_get(kid, h, &v)) {
                hits++;
                chk = fnv_mix(chk, (uint64_t)v);
            } else {
                misses++;
                chk = fnv_mix(chk, (uint64_t)(kid + 1));
            }
        } else {
            if (map_del(kid, h)) {
                dels++;
            }
        }
    }

    uint64_t live_sum = 0;
    for (int32_t i = 0; i < g_cap; i++) {
        if (g_state[i] == 1) {
            live_sum += (uint64_t)g_val[i];
        }
    }
    chk = fnv_mix(chk, (uint64_t)g_used);
    chk = fnv_mix(chk, hits);
    chk = fnv_mix(chk, misses);
    chk = fnv_mix(chk, dels);
    chk = fnv_mix(chk, live_sum);
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
