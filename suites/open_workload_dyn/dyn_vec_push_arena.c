#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * 1099511628211ULL;
}

static void shell_sort_pass(int64_t *vals, uint8_t *tags, int32_t n, int32_t gap) {
    for (int32_t i = gap; i < n; i++) {
        int64_t key_v = vals[i];
        uint8_t key_t = tags[i];
        int32_t j = i;
        while (j >= gap && vals[j - gap] > key_v) {
            vals[j] = vals[j - gap];
            tags[j] = tags[j - gap];
            j -= gap;
        }
        vals[j] = key_v;
        tags[j] = key_t;
    }
}

static uint64_t run_arena_round(int32_t round_idx, uint32_t *seed) {
    int32_t n = 256 + (int32_t)(lcg_next(seed) & 1023u);
    int32_t val_cap = 0, val_len = 0;
    int64_t *vals = NULL;
    int32_t tag_cap = 0, tag_len = 0;
    uint8_t *tags = NULL;

    for (int32_t i = 0; i < n; i++) {
        uint32_t r = lcg_next(seed);
        int64_t v = (int64_t)(r ^ (uint32_t)(round_idx * 131 + i * 17));
        if (val_len >= val_cap) {
            int32_t next_cap = val_cap == 0 ? 4 : val_cap * 2;
            vals = (int64_t *)realloc(vals, (size_t)next_cap * sizeof(int64_t));
            val_cap = next_cap;
        }
        vals[val_len++] = v;

        if (tag_len >= tag_cap) {
            int32_t next_cap = tag_cap == 0 ? 4 : tag_cap * 2;
            tags = (uint8_t *)realloc(tags, (size_t)next_cap * sizeof(uint8_t));
            tag_cap = next_cap;
        }
        tags[tag_len++] = (uint8_t)((r >> 24) & 255u);
    }

    for (int32_t i = 0; i < n; i++) {
        int64_t prev = i > 0 ? vals[i - 1] : 0;
        vals[i] = (vals[i] ^ (prev >> 3)) + (int64_t)tags[i];
    }

    const int32_t gaps[8] = {701, 301, 132, 57, 23, 10, 4, 1};
    for (int gi = 0; gi < 8; gi++) {
        int32_t g = gaps[gi];
        if (g < n) {
            shell_sort_pass(vals, tags, n, g);
        }
    }

    uint64_t h = 14695981039346656037ULL;
    h = fnv_mix(h, (uint64_t)val_len);
    for (int32_t i = 0; i < n; i++) {
        h = fnv_mix(h, (uint64_t)vals[i]);
        h = fnv_mix(h, (uint64_t)tags[i]);
    }
    free(vals);
    free(tags);
    return h;
}

int main(void) {
    uint32_t seed = 0x13579BDFu;
    uint64_t chk = 14695981039346656037ULL;
    for (int32_t r = 0; r < 4000; r++) {
        uint64_t rh = run_arena_round(r, &seed);
        chk = fnv_mix(chk, rh);
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
