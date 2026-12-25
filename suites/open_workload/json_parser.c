#include <stdint.h>
#include <stdio.h>
#include <string.h>

#define BUF_CAP 262144
#define FNV_OFFSET 14695981039346656037ULL
#define FNV_PRIME  1099511628211ULL

static uint8_t g_buf[BUF_CAP];
static int32_t g_len;

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static void append_byte(uint8_t b) {
    if (g_len < BUF_CAP) {
        g_buf[g_len++] = b;
    }
}

static void append_cstr(const char *s) {
    while (*s != '\0' && g_len < BUF_CAP) {
        g_buf[g_len++] = (uint8_t)(*s);
        s++;
    }
}

static void append_i32(int32_t v) {
    uint8_t digits[16];
    int32_t n = 0;
    uint32_t u;
    if (v < 0) {
        append_byte('-');
        u = (uint32_t)(0 - v);
    } else {
        u = (uint32_t)v;
    }
    if (u == 0) {
        append_byte('0');
        return;
    }
    while (u > 0 && n < 16) {
        uint32_t q = u / 10u;
        digits[n++] = (uint8_t)('0' + (u - q * 10u));
        u = q;
    }
    for (int32_t i = n - 1; i >= 0; i--) {
        append_byte(digits[i]);
    }
}

static int32_t build_json_payload(void) {
    uint32_t rng = 0x13579BDFu;
    g_len = 0;
    append_byte('[');
    int32_t count = 0;
    while (g_len + 256 < BUF_CAP) {
        if (count > 0) {
            append_byte(',');
        }
        uint32_t r1 = lcg_next(&rng) >> 16;
        uint32_t r2 = lcg_next(&rng) >> 16;
        uint32_t r3 = lcg_next(&rng) >> 16;
        append_cstr("{\"id\":");
        append_i32(count * 3 + (int32_t)(r1 & 127u));
        append_cstr(",\"name\":\"item_");
        append_i32((int32_t)(r2 & 9999u));
        if ((r3 & 7u) == 0u) {
            append_cstr("\\\"q\\n");
        }
        append_cstr("\",\"ok\":");
        if ((r3 & 1u) != 0u) {
            append_cstr("true");
        } else {
            append_cstr("false");
        }
        append_cstr(",\"meta\":{\"k\":");
        append_i32((int32_t)(r1 & 1023u) - 512);
        append_cstr(",\"tags\":[\"a\",\"bc\",\"def\"],\"vals\":[");
        int32_t nvals = 3 + (int32_t)(r2 & 3u);
        for (int32_t j = 0; j < nvals; j++) {
            if (j > 0) append_byte(',');
            uint32_t rv = lcg_next(&rng) >> 16;
            append_i32((int32_t)(rv & 2047u) - 1024);
        }
        if ((r3 & 3u) == 0u) {
            append_cstr("],\"opt\":null}}");
        } else {
            append_cstr("],\"opt\":{\"z\":");
            append_i32((int32_t)(r3 & 255u));
            append_cstr("}}}");
        }
        count++;
    }
    append_byte(']');
    return g_len;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * FNV_PRIME;
}

typedef struct {
    const uint8_t *buf;
    int32_t len;
    int32_t pos;
    uint64_t hash;
    uint64_t num_sum;
    uint64_t str_len_sum;
    uint64_t tok_count;
} JsonParser;

static inline void jp_skip_ws(JsonParser *p) {
    while (p->pos < p->len) {
        uint8_t c = p->buf[p->pos];
        if (c == ' ' || c == '\t' || c == '\n' || c == '\r') {
            p->pos++;
        } else {
            break;
        }
    }
}

static void jp_parse_string(JsonParser *p) {
    p->pos++; // skip '"'
    uint64_t sh = 2166136261ULL;
    uint64_t sl = 0;
    while (p->pos < p->len) {
        uint8_t c = p->buf[p->pos++];
        if (c == '"') {
            break;
        }
        if (c == '\\' && p->pos < p->len) {
            uint8_t e = p->buf[p->pos++];
            sh = (sh ^ (uint64_t)(e + 128u)) * 16777619ULL;
            sl++;
        } else {
            sh = (sh ^ (uint64_t)c) * 16777619ULL;
            sl++;
        }
    }
    p->hash = fnv_mix(p->hash, sh);
    p->str_len_sum += sl;
    p->tok_count++;
}

static void jp_parse_number(JsonParser *p) {
    int32_t neg = 0;
    if (p->pos < p->len && p->buf[p->pos] == '-') {
        neg = 1;
        p->pos++;
    }
    int64_t v = 0;
    while (p->pos < p->len) {
        uint8_t c = p->buf[p->pos];
        if (c >= '0' && c <= '9') {
            v = v * 10 + (int64_t)(c - '0');
            p->pos++;
        } else {
            break;
        }
    }
    if (neg) {
        v = -v;
    }
    p->num_sum += (uint64_t)v;
    p->hash = fnv_mix(p->hash, (uint64_t)v);
    p->tok_count++;
}

static int32_t jp_parse_value(JsonParser *p, int32_t depth) {
    if (depth > 32) return 0;
    jp_skip_ws(p);
    if (p->pos >= p->len) return 0;
    uint8_t c = p->buf[p->pos];
    if (c == '{') {
        p->pos++;
        p->tok_count++;
        p->hash = fnv_mix(p->hash, 0x7Bu);
        jp_skip_ws(p);
        if (p->pos < p->len && p->buf[p->pos] == '}') {
            p->pos++;
            return 1;
        }
        int32_t fields = 0;
        while (p->pos < p->len) {
            jp_skip_ws(p);
            if (p->pos < p->len && p->buf[p->pos] == '"') {
                jp_parse_string(p);
            } else {
                return 0;
            }
            jp_skip_ws(p);
            if (p->pos < p->len && p->buf[p->pos] == ':') {
                p->pos++;
            } else {
                return 0;
            }
            if (!jp_parse_value(p, depth + 1)) return 0;
            fields++;
            jp_skip_ws(p);
            if (p->pos < p->len && p->buf[p->pos] == ',') {
                p->pos++;
            } else if (p->pos < p->len && p->buf[p->pos] == '}') {
                p->pos++;
                p->hash = fnv_mix(p->hash, (uint64_t)fields);
                return 1;
            } else {
                return 0;
            }
        }
        return 0;
    } else if (c == '[') {
        p->pos++;
        p->tok_count++;
        p->hash = fnv_mix(p->hash, 0x5Bu);
        jp_skip_ws(p);
        if (p->pos < p->len && p->buf[p->pos] == ']') {
            p->pos++;
            return 1;
        }
        int32_t elems = 0;
        while (p->pos < p->len) {
            if (!jp_parse_value(p, depth + 1)) return 0;
            elems++;
            jp_skip_ws(p);
            if (p->pos < p->len && p->buf[p->pos] == ',') {
                p->pos++;
            } else if (p->pos < p->len && p->buf[p->pos] == ']') {
                p->pos++;
                p->hash = fnv_mix(p->hash, (uint64_t)elems);
                return 1;
            } else {
                return 0;
            }
        }
        return 0;
    } else if (c == '"') {
        jp_parse_string(p);
        return 1;
    } else if (c == '-' || (c >= '0' && c <= '9')) {
        jp_parse_number(p);
        return 1;
    } else if (c == 't' && p->pos + 4 <= p->len) {
        p->pos += 4;
        p->hash = fnv_mix(p->hash, 11u);
        p->tok_count++;
        return 1;
    } else if (c == 'f' && p->pos + 5 <= p->len) {
        p->pos += 5;
        p->hash = fnv_mix(p->hash, 22u);
        p->tok_count++;
        return 1;
    } else if (c == 'n' && p->pos + 4 <= p->len) {
        p->pos += 4;
        p->hash = fnv_mix(p->hash, 33u);
        p->tok_count++;
        return 1;
    }
    return 0;
}

int main(void) {
    int32_t len = build_json_payload();
    uint64_t chk = 0;
    const int32_t iters = 20;
    for (int32_t it = 0; it < iters; it++) {
        JsonParser p;
        p.buf = g_buf;
        p.len = len;
        p.pos = 0;
        p.hash = FNV_OFFSET;
        p.num_sum = 0;
        p.str_len_sum = 0;
        p.tok_count = 0;
        int32_t ok = jp_parse_value(&p, 0);
        if (!ok) {
            fprintf(stderr, "PARSE_FAIL iter=%d pos=%d\n", it, p.pos);
            return 1;
        }
        uint64_t iter_chk = p.hash ^ p.num_sum ^ (p.str_len_sum << 16) ^ (p.tok_count << 32);
        chk = fnv_mix(chk, iter_chk + (uint64_t)it);
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
