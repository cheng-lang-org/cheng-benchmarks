#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t mbj_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

typedef struct {
    int32_t kind;
    int64_t int_val;
    int32_t str_off;
    int32_t str_len;
    int32_t key_off;
    int32_t key_len;
    int32_t first_child;
    int32_t next_sibling;
} JsonNode;

typedef struct {
    JsonNode nodes[256];
    int32_t node_count;
    uint8_t src[4096];
    int32_t src_len;
    int32_t pos;
    int32_t err;
} JsonDoc;

static inline void mbj_emit_byte(uint8_t buf[4096], int32_t *pos, int32_t b) {
    if (*pos < 4096) {
        buf[*pos] = (uint8_t)(b & 255);
        (*pos)++;
    }
}

static inline void mbj_emit_lit(uint8_t buf[4096], int32_t *pos, int32_t a, int32_t b, int32_t c, int32_t d) {
    mbj_emit_byte(buf, pos, a);
    mbj_emit_byte(buf, pos, b);
    mbj_emit_byte(buf, pos, c);
    mbj_emit_byte(buf, pos, d);
}

static void mbj_emit_int(uint8_t buf[4096], int32_t *pos, int64_t v) {
    uint8_t digits[24];
    int32_t n = 0;
    int64_t cur = v;
    if (cur < 0) {
        mbj_emit_byte(buf, pos, 45);
        cur = -cur;
    }
    if (cur == 0) {
        mbj_emit_byte(buf, pos, 48);
        return;
    }
    while (cur > 0 && n < 24) {
        int64_t q = cur / 10;
        int64_t r = cur - q * 10;
        digits[n++] = (uint8_t)(48 + (int32_t)r);
        cur = q;
    }
    for (int32_t i = n - 1; i >= 0; i--) {
        mbj_emit_byte(buf, pos, (int32_t)digits[i]);
    }
}

static int32_t mbj_build_input(uint8_t buf[4096], uint32_t seed) {
    int32_t p = 0;
    uint32_t s = seed;
    mbj_emit_byte(buf, &p, 123);
    mbj_emit_byte(buf, &p, 34);
    mbj_emit_byte(buf, &p, 105);
    mbj_emit_byte(buf, &p, 100);
    mbj_emit_byte(buf, &p, 34);
    mbj_emit_byte(buf, &p, 58);
    s = s * 1664525U + 1013904223U;
    mbj_emit_int(buf, &p, (int64_t)(s & 65535U));
    mbj_emit_byte(buf, &p, 44);
    mbj_emit_byte(buf, &p, 34);
    mbj_emit_lit(buf, &p, 97, 99, 116, 118);
    mbj_emit_byte(buf, &p, 34);
    mbj_emit_byte(buf, &p, 58);
    if ((s & 1U) == 0U) {
        mbj_emit_lit(buf, &p, 116, 114, 117, 101);
    } else {
        mbj_emit_lit(buf, &p, 102, 97, 108, 115);
        mbj_emit_byte(buf, &p, 101);
    }
    mbj_emit_byte(buf, &p, 44);
    mbj_emit_byte(buf, &p, 34);
    mbj_emit_lit(buf, &p, 114, 101, 99, 115);
    mbj_emit_byte(buf, &p, 34);
    mbj_emit_byte(buf, &p, 58);
    mbj_emit_byte(buf, &p, 91);
    for (int32_t i = 0; i < 10; i++) {
        if (i > 0) mbj_emit_byte(buf, &p, 44);
        s = s * 1664525U + 1013904223U;
        mbj_emit_byte(buf, &p, 123);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 117);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 58);
        mbj_emit_int(buf, &p, (int64_t)(i * 100) + (int64_t)((s >> 16) & 255U) - 128);
        mbj_emit_byte(buf, &p, 44);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 115);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 58);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 110);
        mbj_emit_byte(buf, &p, 97 + (int32_t)((s >> 8) & 15U));
        mbj_emit_byte(buf, &p, 92);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 48 + (i & 7));
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 44);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 111);
        mbj_emit_byte(buf, &p, 107);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 58);
        if ((i & 1) == 0) {
            mbj_emit_lit(buf, &p, 116, 114, 117, 101);
        } else {
            mbj_emit_lit(buf, &p, 110, 117, 108, 108);
        }
        mbj_emit_byte(buf, &p, 44);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 97);
        mbj_emit_byte(buf, &p, 34);
        mbj_emit_byte(buf, &p, 58);
        mbj_emit_byte(buf, &p, 91);
        for (int32_t j = 0; j < 4; j++) {
            if (j > 0) mbj_emit_byte(buf, &p, 44);
            s = s * 1664525U + 1013904223U;
            mbj_emit_int(buf, &p, (int64_t)((s >> 20) & 1023U));
        }
        mbj_emit_byte(buf, &p, 93);
        mbj_emit_byte(buf, &p, 125);
    }
    mbj_emit_byte(buf, &p, 93);
    mbj_emit_byte(buf, &p, 125);
    return p;
}

static inline void mbj_skip_ws(JsonDoc *doc) {
    while (doc->pos < doc->src_len) {
        int32_t c = (int32_t)doc->src[doc->pos];
        if (c == 32 || c == 10 || c == 13 || c == 9) {
            doc->pos++;
        } else {
            break;
        }
    }
}

static int32_t mbj_alloc_node(JsonDoc *doc, int32_t kind) {
    if (doc->node_count >= 256) {
        doc->err = 1;
        return -1;
    }
    int32_t idx = doc->node_count++;
    doc->nodes[idx].kind = kind;
    doc->nodes[idx].int_val = 0;
    doc->nodes[idx].str_off = 0;
    doc->nodes[idx].str_len = 0;
    doc->nodes[idx].key_off = 0;
    doc->nodes[idx].key_len = 0;
    doc->nodes[idx].first_child = -1;
    doc->nodes[idx].next_sibling = -1;
    return idx;
}

static bool mbj_parse_string_span(JsonDoc *doc, int32_t *out_off, int32_t *out_len) {
    if (doc->pos >= doc->src_len || (int32_t)doc->src[doc->pos] != 34) {
        doc->err = 2;
        return false;
    }
    doc->pos++;
    int32_t start = doc->pos;
    while (doc->pos < doc->src_len) {
        int32_t c = (int32_t)doc->src[doc->pos];
        if (c == 92) {
            doc->pos += 2;
            continue;
        }
        if (c == 34) {
            *out_off = start;
            *out_len = doc->pos - start;
            doc->pos++;
            return true;
        }
        doc->pos++;
    }
    doc->err = 3;
    return false;
}

static int32_t mbj_parse_value(JsonDoc *doc) {
    int32_t stk_node[32];
    int32_t stk_prev[32];
    int32_t stk_kind[32];
    int32_t sp = 0;
    int32_t root = -1;
    bool has_key = false;
    int32_t pend_k_off = 0;
    int32_t pend_k_len = 0;
    while (true) {
        if (doc->err != 0) return -1;
        if (sp > 0 && !has_key) {
            mbj_skip_ws(doc);
            if (stk_prev[sp - 1] >= 0) {
                if (doc->pos < doc->src_len && (int32_t)doc->src[doc->pos] == 44) {
                    doc->pos++;
                } else if (stk_kind[sp - 1] == 5 && doc->pos < doc->src_len && (int32_t)doc->src[doc->pos] == 125) {
                    doc->pos++;
                    sp--;
                    if (sp == 0) return root;
                    continue;
                } else if (stk_kind[sp - 1] == 4 && doc->pos < doc->src_len && (int32_t)doc->src[doc->pos] == 93) {
                    doc->pos++;
                    sp--;
                    if (sp == 0) return root;
                    continue;
                } else {
                    doc->err = 7;
                    return -1;
                }
            } else {
                if (stk_kind[sp - 1] == 5 && doc->pos < doc->src_len && (int32_t)doc->src[doc->pos] == 125) {
                    doc->pos++;
                    sp--;
                    if (sp == 0) return root;
                    continue;
                }
                if (stk_kind[sp - 1] == 4 && doc->pos < doc->src_len && (int32_t)doc->src[doc->pos] == 93) {
                    doc->pos++;
                    sp--;
                    if (sp == 0) return root;
                    continue;
                }
            }
            if (stk_kind[sp - 1] == 5) {
                mbj_skip_ws(doc);
                if (!mbj_parse_string_span(doc, &pend_k_off, &pend_k_len)) return -1;
                mbj_skip_ws(doc);
                if (doc->pos >= doc->src_len || (int32_t)doc->src[doc->pos] != 58) {
                    doc->err = 6;
                    return -1;
                }
                doc->pos++;
                has_key = true;
            }
        }
        mbj_skip_ws(doc);
        if (doc->pos >= doc->src_len) {
            doc->err = 5;
            return -1;
        }
        int32_t c = (int32_t)doc->src[doc->pos];
        int32_t node_idx = -1;
        int32_t push_kind = 0;
        if (c == 123) {
            node_idx = mbj_alloc_node(doc, 5);
            doc->pos++;
            push_kind = 5;
        } else if (c == 91) {
            node_idx = mbj_alloc_node(doc, 4);
            doc->pos++;
            push_kind = 4;
        } else if (c == 34) {
            int32_t s_off = 0, s_len = 0;
            if (!mbj_parse_string_span(doc, &s_off, &s_len)) return -1;
            node_idx = mbj_alloc_node(doc, 3);
            if (node_idx >= 0) {
                doc->nodes[node_idx].str_off = s_off;
                doc->nodes[node_idx].str_len = s_len;
            }
        } else if (c == 116) {
            doc->pos += 4;
            node_idx = mbj_alloc_node(doc, 1);
            if (node_idx >= 0) doc->nodes[node_idx].int_val = 1;
        } else if (c == 102) {
            doc->pos += 5;
            node_idx = mbj_alloc_node(doc, 1);
        } else if (c == 110) {
            doc->pos += 4;
            node_idx = mbj_alloc_node(doc, 0);
        } else {
            bool neg = false;
            if (c == 45) {
                neg = true;
                doc->pos++;
            }
            int64_t v = 0;
            while (doc->pos < doc->src_len) {
                int32_t d = (int32_t)doc->src[doc->pos];
                if (d < 48 || d > 57) break;
                v = v * 10 + (int64_t)(d - 48);
                doc->pos++;
            }
            if (neg) v = -v;
            node_idx = mbj_alloc_node(doc, 2);
            if (node_idx >= 0) doc->nodes[node_idx].int_val = v;
        }
        if (node_idx < 0) return -1;
        if (sp == 0) {
            root = node_idx;
        } else {
            int32_t p_node = stk_node[sp - 1];
            int32_t prev = stk_prev[sp - 1];
            if (has_key) {
                doc->nodes[node_idx].key_off = pend_k_off;
                doc->nodes[node_idx].key_len = pend_k_len;
                has_key = false;
            }
            if (prev < 0) doc->nodes[p_node].first_child = node_idx;
            else doc->nodes[prev].next_sibling = node_idx;
            stk_prev[sp - 1] = node_idx;
        }
        if (push_kind != 0) {
            if (sp >= 32) { doc->err = 4; return -1; }
            stk_node[sp] = node_idx;
            stk_prev[sp] = -1;
            stk_kind[sp] = push_kind;
            sp++;
        } else if (sp == 0) {
            return root;
        }
    }
    return root;
}

static void mbj_serialize_node(const JsonDoc *doc, int32_t root_idx, uint8_t out[4096], int32_t *out_pos) {
    if (root_idx < 0) return;
    int32_t stk_cur[32];
    int32_t stk_close[32];
    bool stk_is_obj[32];
    bool stk_first[32];
    int32_t sp = 1;
    stk_cur[0] = root_idx;
    stk_close[0] = 0;
    stk_is_obj[0] = false;
    stk_first[0] = true;
    while (sp > 0) {
        int32_t cur = stk_cur[sp - 1];
        if (cur < 0) {
            int32_t cl = stk_close[sp - 1];
            if (cl != 0) mbj_emit_byte(out, out_pos, cl);
            sp--;
            continue;
        }
        if (stk_close[sp - 1] == 0) stk_cur[sp - 1] = -1;
        else stk_cur[sp - 1] = doc->nodes[cur].next_sibling;
        if (!stk_first[sp - 1]) mbj_emit_byte(out, out_pos, 44);
        else stk_first[sp - 1] = false;
        if (stk_is_obj[sp - 1]) {
            mbj_emit_byte(out, out_pos, 34);
            int32_t k_off = doc->nodes[cur].key_off;
            int32_t k_len = doc->nodes[cur].key_len;
            for (int32_t i = 0; i < k_len; i++) {
                mbj_emit_byte(out, out_pos, (int32_t)doc->src[k_off + i]);
            }
            mbj_emit_byte(out, out_pos, 34);
            mbj_emit_byte(out, out_pos, 58);
        }
        JsonNode nd = doc->nodes[cur];
        if (nd.kind == 0) {
            mbj_emit_lit(out, out_pos, 110, 117, 108, 108);
        } else if (nd.kind == 1) {
            if (nd.int_val != 0) mbj_emit_lit(out, out_pos, 116, 114, 117, 101);
            else {
                mbj_emit_lit(out, out_pos, 102, 97, 108, 115);
                mbj_emit_byte(out, out_pos, 101);
            }
        } else if (nd.kind == 2) {
            mbj_emit_int(out, out_pos, nd.int_val);
        } else if (nd.kind == 3) {
            mbj_emit_byte(out, out_pos, 34);
            for (int32_t i = 0; i < nd.str_len; i++) {
                mbj_emit_byte(out, out_pos, (int32_t)doc->src[nd.str_off + i]);
            }
            mbj_emit_byte(out, out_pos, 34);
        } else if (nd.kind == 4) {
            mbj_emit_byte(out, out_pos, 91);
            if (sp < 32) {
                stk_cur[sp] = nd.first_child;
                stk_close[sp] = 93;
                stk_is_obj[sp] = false;
                stk_first[sp] = true;
                sp++;
            }
        } else if (nd.kind == 5) {
            mbj_emit_byte(out, out_pos, 123);
            if (sp < 32) {
                stk_cur[sp] = nd.first_child;
                stk_close[sp] = 125;
                stk_is_obj[sp] = true;
                stk_first[sp] = true;
                sp++;
            }
        }
    }
}

static uint64_t mbj_hash_doc(const JsonDoc *doc, const uint8_t out[4096], int32_t out_len) {
    uint64_t h = 14695981039346656037ULL;
    for (int32_t i = 0; i < out_len; i++) {
        h = (h ^ (uint64_t)out[i]) * 1099511628211ULL;
    }
    for (int32_t i = 0; i < doc->node_count; i++) {
        h = (h ^ (uint64_t)doc->nodes[i].kind ^ (uint64_t)doc->nodes[i].int_val) * 1099511628211ULL;
    }
    return h ^ ((uint64_t)doc->node_count << 40);
}

int main(void) {
    static JsonDoc doc1;
    static JsonDoc doc2;
    uint8_t ser[4096];
    const int32_t iters = 2000;
    uint64_t chk = 0;
    uint64_t t0 = mbj_mono_ns();
    for (int32_t it = 0; it < iters; it++) {
        doc1.node_count = 0;
        doc1.pos = 0;
        doc1.err = 0;
        doc1.src_len = mbj_build_input(doc1.src, 0x13579BDFU + (uint32_t)(it * 7919));
        int32_t root1 = mbj_parse_value(&doc1);
        int32_t ser_len = 0;
        mbj_serialize_node(&doc1, root1, ser, &ser_len);
        doc2.node_count = 0;
        doc2.pos = 0;
        doc2.err = 0;
        doc2.src_len = ser_len;
        for (int32_t j = 0; j < ser_len; j++) {
            doc2.src[j] = ser[j];
        }
        (void)mbj_parse_value(&doc2);
        chk ^= mbj_hash_doc(&doc2, ser, ser_len);
    }
    uint64_t dt = mbj_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
