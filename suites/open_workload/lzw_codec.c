#include <stdint.h>
#include <stdio.h>

#define SRC_LEN 32768
#define MAX_CODES 65536
#define DICT_SIZE 4096
#define HASH_SIZE 8192
#define FNV_OFFSET 14695981039346656037ULL
#define FNV_PRIME  1099511628211ULL

static uint8_t g_src[SRC_LEN];
static uint16_t g_codes[MAX_CODES];
static uint8_t g_dst[SRC_LEN];

static int32_t g_dict_prefix[DICT_SIZE];
static uint8_t g_dict_byte[DICT_SIZE];
static int32_t g_ht_key[HASH_SIZE];
static int16_t g_ht_code[HASH_SIZE];
static uint8_t g_stack[DICT_SIZE];

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * FNV_PRIME;
}

static void build_input(void) {
    static const char *phrases[8] = {
        "fn compute_hash(key: uint64): uint64 = return (key * 1099511628211) ^ 0x55;\n",
        "if node.dirty && node.children > 0: relayout_subtree(node, width, height)\n",
        "{\"service\":\"edge-router\",\"status\":\"healthy\",\"latency_ms\":12,\"ok\":true}\n",
        "for i in 0..<n: acc = acc + weights[i] * values[i];\n",
        "let entry = table.lookup(token); if entry >= 0: return entry;\n",
        "while head < tail: let u = queue[head]; head = head + 1;\n",
        "type Box = object\n    x: int32\n    y: int32\n    w: int32\n    h: int32\n",
        "return CHECKSUM_OK_2026_OPEN_WORKLOAD_BENCHMARK_SUITE;\n"
    };
    uint32_t rng = 0x51A7F00Du;
    int32_t pos = 0;
    int32_t idx = 0;
    while (pos < SRC_LEN) {
        uint32_t r = lcg_next(&rng) >> 16;
        const char *p = phrases[r & 7u];
        while (*p != '\0' && pos < SRC_LEN) {
            g_src[pos++] = (uint8_t)(*p);
            p++;
        }
        if ((r & 15u) == 0u && pos + 8 < SRC_LEN) {
            g_src[pos++] = (uint8_t)('0' + (idx % 10));
            g_src[pos++] = (uint8_t)('a' + ((r >> 4) % 26u));
            g_src[pos++] = '\n';
        }
        idx++;
    }
}

static inline void ht_clear(void) {
    for (int32_t i = 0; i < HASH_SIZE; i++) {
        g_ht_code[i] = -1;
    }
}

static int32_t ht_find(int32_t prefix, uint8_t ch) {
    int32_t key = (prefix << 8) | (int32_t)ch;
    int32_t slot = ((key * 2654435761u) >> 19) & (HASH_SIZE - 1);
    while (g_ht_code[slot] >= 0) {
        if (g_ht_key[slot] == key) return (int32_t)g_ht_code[slot];
        slot = (slot + 1) & (HASH_SIZE - 1);
    }
    return -1;
}

static void ht_insert(int32_t prefix, uint8_t ch, int32_t code) {
    int32_t key = (prefix << 8) | (int32_t)ch;
    int32_t slot = ((key * 2654435761u) >> 19) & (HASH_SIZE - 1);
    while (g_ht_code[slot] >= 0) {
        slot = (slot + 1) & (HASH_SIZE - 1);
    }
    g_ht_key[slot] = key;
    g_ht_code[slot] = (int16_t)code;
}

static int32_t lzw_compress(const uint8_t *src, int32_t len, uint16_t *out) {
    ht_clear();
    int32_t next_code = 257; // 256 = clear/reset code
    int32_t out_len = 0;
    int32_t w = (int32_t)src[0];
    for (int32_t i = 1; i < len; i++) {
        uint8_t c = src[i];
        int32_t found = ht_find(w, c);
        if (found >= 0) {
            w = found;
        } else {
            if (out_len < MAX_CODES) out[out_len++] = (uint16_t)w;
            if (next_code < DICT_SIZE) {
                ht_insert(w, c, next_code++);
            } else {
                if (out_len < MAX_CODES) out[out_len++] = 256u;
                ht_clear();
                next_code = 257;
            }
            w = (int32_t)c;
        }
    }
    if (out_len < MAX_CODES) out[out_len++] = (uint16_t)w;
    return out_len;
}

static int32_t lzw_decompress(const uint16_t *codes, int32_t code_len, uint8_t *dst) {
    int32_t next_code = 257;
    int32_t out_len = 0;
    int32_t i = 0;
    int32_t prev = -1;
    uint8_t first_char = 0;
    while (i < code_len) {
        int32_t k = (int32_t)codes[i++];
        if (k == 256) {
            next_code = 257;
            prev = -1;
            continue;
        }
        int32_t sp = 0;
        if (prev < 0) {
            first_char = (uint8_t)k;
            if (out_len < SRC_LEN) dst[out_len++] = first_char;
            prev = k;
            continue;
        }
        int32_t cur = k;
        if (cur >= next_code) {
            g_stack[sp++] = first_char;
            cur = prev;
        }
        while (cur >= 257 && sp < DICT_SIZE) {
            g_stack[sp++] = g_dict_byte[cur];
            cur = g_dict_prefix[cur];
        }
        first_char = (uint8_t)cur;
        if (out_len < SRC_LEN) dst[out_len++] = first_char;
        for (int32_t s = sp - 1; s >= 0; s--) {
            if (out_len < SRC_LEN) dst[out_len++] = g_stack[s];
        }
        if (next_code < DICT_SIZE) {
            g_dict_prefix[next_code] = prev;
            g_dict_byte[next_code] = first_char;
            next_code++;
        }
        prev = k;
    }
    return out_len;
}

int main(void) {
    build_input();
    uint64_t chk = FNV_OFFSET;
    const int32_t iters = 40;
    for (int32_t it = 0; it < iters; it++) {
        g_src[it * 71 & (SRC_LEN - 1)] = (uint8_t)('A' + (it % 26));
        int32_t clen = lzw_compress(g_src, SRC_LEN, g_codes);
        int32_t dlen = lzw_decompress(g_codes, clen, g_dst);
        if (dlen != SRC_LEN) {
            fprintf(stderr, "LEN_MISMATCH iter=%d got=%d want=%d\n", it, dlen, SRC_LEN);
            return 1;
        }
        uint64_t dh = FNV_OFFSET;
        for (int32_t i = 0; i < SRC_LEN; i++) {
            if (g_dst[i] != g_src[i]) {
                fprintf(stderr, "BYTE_MISMATCH iter=%d pos=%d\n", it, i);
                return 1;
            }
            dh = (dh ^ (uint64_t)g_dst[i]) * FNV_PRIME;
        }
        chk = fnv_mix(chk, (uint64_t)clen);
        chk = fnv_mix(chk, dh);
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
