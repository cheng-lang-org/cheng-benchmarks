#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * 1099511628211ULL;
}

static void init_keys(uint8_t **pool_out, int32_t count) {
    uint8_t *pool = (uint8_t *)malloc((size_t)count * 16);
    uint32_t rng = 0xCAFEBABEu;
    for (int32_t k = 0; k < count; k++) {
        int32_t base = k * 16;
        pool[base + 0] = 'k';
        pool[base + 1] = 'e';
        pool[base + 2] = 'y';
        pool[base + 3] = '_';
        uint32_t v = (uint32_t)k;
        for (int d = 0; d < 6; d++) {
            uint32_t q = v / 10u;
            pool[base + 9 - d] = (uint8_t)(48u + (v - q * 10u));
            v = q;
        }
        uint32_t r = lcg_next(&rng);
        for (int j = 0; j < 6; j++) {
            pool[base + 10 + j] = (uint8_t)(97u + ((r >> (j * 4)) & 15u));
        }
    }
    *pool_out = pool;
}

static uint64_t hash_key(const uint8_t *pool, int32_t kid) {
    int32_t base = kid * 16;
    uint64_t h = 14695981039346656037ULL;
    for (int j = 0; j < 16; j++) {
        h = (h ^ (uint64_t)pool[base + j]) * 1099511628211ULL;
    }
    return h;
}

static int keys_eq(const uint8_t *pool, int32_t a, int32_t b) {
    int32_t ba = a * 16;
    int32_t bb = b * 16;
    for (int j = 0; j < 16; j++) {
        if (pool[ba + j] != pool[bb + j]) return 0;
    }
    return 1;
}

typedef struct {
    uint8_t *state;
    uint64_t *hash;
    int32_t *key_id;
    int64_t *val;
    int32_t cap;
    int32_t used;
    int32_t tombs;
} DynMap;

static void rehash(DynMap *m, int32_t new_cap) {
    uint8_t *n_state = (uint8_t *)calloc((size_t)new_cap, sizeof(uint8_t));
    uint64_t *n_hash = (uint64_t *)calloc((size_t)new_cap, sizeof(uint64_t));
    int32_t *n_key_id = (int32_t *)calloc((size_t)new_cap, sizeof(int32_t));
    int64_t *n_val = (int64_t *)calloc((size_t)new_cap, sizeof(int64_t));
    int32_t mask = new_cap - 1;
    int32_t moved = 0;
    for (int32_t i = 0; i < m->cap; i++) {
        if (m->state[i] == 1) {
            int32_t slot = (int32_t)(m->hash[i] & (uint64_t)mask);
            while (n_state[slot] == 1) slot = (slot + 1) & mask;
            n_state[slot] = 1;
            n_hash[slot] = m->hash[i];
            n_key_id[slot] = m->key_id[i];
            n_val[slot] = m->val[i];
            moved++;
        }
    }
    free(m->state);
    free(m->hash);
    free(m->key_id);
    free(m->val);
    m->state = n_state;
    m->hash = n_hash;
    m->key_id = n_key_id;
    m->val = n_val;
    m->cap = new_cap;
    m->used = moved;
    m->tombs = 0;
}

static void map_put(DynMap *m, const uint8_t *pool, int32_t kid, uint64_t h, int64_t v) {
    if ((m->used + m->tombs) * 10 >= m->cap * 7) {
        int32_t next_cap = m->cap;
        if (m->used * 2 >= m->cap) next_cap = m->cap * 2;
        rehash(m, next_cap);
    }
    int32_t mask = m->cap - 1;
    int32_t slot = (int32_t)(h & (uint64_t)mask);
    int32_t first_tomb = -1;
    for (int32_t p = 0; p < m->cap; p++) {
        uint8_t st = m->state[slot];
        if (st == 0) {
            int32_t dst = slot;
            if (first_tomb >= 0) {
                dst = first_tomb;
                m->tombs--;
            }
            m->state[dst] = 1;
            m->hash[dst] = h;
            m->key_id[dst] = kid;
            m->val[dst] = v;
            m->used++;
            return;
        } else if (st == 2) {
            if (first_tomb < 0) first_tomb = slot;
        } else if (m->hash[slot] == h && keys_eq(pool, m->key_id[slot], kid)) {
            m->val[slot] = v;
            return;
        }
        slot = (slot + 1) & mask;
    }
}

static int map_get(const DynMap *m, const uint8_t *pool, int32_t kid, uint64_t h, int64_t *out_val) {
    int32_t mask = m->cap - 1;
    int32_t slot = (int32_t)(h & (uint64_t)mask);
    for (int32_t p = 0; p < m->cap; p++) {
        uint8_t st = m->state[slot];
        if (st == 0) return 0;
        if (st == 1 && m->hash[slot] == h && keys_eq(pool, m->key_id[slot], kid)) {
            *out_val = m->val[slot];
            return 1;
        }
        slot = (slot + 1) & mask;
    }
    return 0;
}

static int map_del(DynMap *m, const uint8_t *pool, int32_t kid, uint64_t h) {
    int32_t mask = m->cap - 1;
    int32_t slot = (int32_t)(h & (uint64_t)mask);
    for (int32_t p = 0; p < m->cap; p++) {
        uint8_t st = m->state[slot];
        if (st == 0) return 0;
        if (st == 1 && m->hash[slot] == h && keys_eq(pool, m->key_id[slot], kid)) {
            m->state[slot] = 2;
            m->used--;
            m->tombs++;
            return 1;
        }
        slot = (slot + 1) & mask;
    }
    return 0;
}

int main(void) {
    const int32_t key_count = 32768;
    uint8_t *pool = NULL;
    init_keys(&pool, key_count);
    uint64_t *hashes = (uint64_t *)malloc((size_t)key_count * sizeof(uint64_t));
    for (int32_t k = 0; k < key_count; k++) hashes[k] = hash_key(pool, k);

    DynMap m = {
        (uint8_t *)calloc(64, sizeof(uint8_t)),
        (uint64_t *)calloc(64, sizeof(uint64_t)),
        (int32_t *)calloc(64, sizeof(int32_t)),
        (int64_t *)calloc(64, sizeof(int64_t)),
        64, 0, 0
    };

    uint32_t rng = 0x13572468u;
    uint64_t chk = 14695981039346656037ULL;
    for (int32_t round = 0; round < 4; round++) {
        for (int32_t k = 0; k < key_count; k++) {
            int64_t v = (int64_t)k * 17 + (int64_t)round;
            map_put(&m, pool, k, hashes[k], v);
        }
        for (int32_t q = 0; q < 40000; q++) {
            uint32_t r = lcg_next(&rng);
            int32_t k = (int32_t)((r >> 4) & 32767u);
            uint32_t op = r & 7u;
            if (op < 5u) {
                int64_t got = 0;
                if (map_get(&m, pool, k, hashes[k], &got)) chk = fnv_mix(chk, (uint64_t)got);
                else chk = fnv_mix(chk, 0xDEADULL);
            } else if (op < 7u) {
                (void)map_del(&m, pool, k, hashes[k]);
            } else {
                int64_t nv = (int64_t)(uint64_t)r ^ (int64_t)k;
                map_put(&m, pool, k, hashes[k], nv);
            }
        }
    }
    chk = fnv_mix(chk, (uint64_t)m.cap);
    chk = fnv_mix(chk, (uint64_t)m.used);
    chk = fnv_mix(chk, (uint64_t)m.tombs);
    for (int32_t i = 0; i < m.cap; i++) {
        if (m.state[i] == 1) chk = fnv_mix(chk, (uint64_t)m.val[i]);
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    free(pool); free(hashes);
    free(m.state); free(m.hash); free(m.key_id); free(m.val);
    return 0;
}
