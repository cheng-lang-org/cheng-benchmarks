#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int32_t kind;
    int32_t key_off;
    int32_t key_len;
    int32_t str_off;
    int32_t str_len;
    int64_t int_val;
    int32_t first_child;
    int32_t next_sib;
} JsonNode;

typedef struct {
    uint8_t *data;
    int32_t len;
    int32_t cap;
} ByteVec;

typedef struct {
    JsonNode *data;
    int32_t len;
    int32_t cap;
} NodeVec;

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * 1099511628211ULL;
}

static void bv_reserve(ByteVec *v, int32_t min_cap) {
    if (min_cap > v->cap) {
        int32_t nc = v->cap == 0 ? 4 : v->cap;
        while (nc < min_cap) nc *= 2;
        v->data = (uint8_t *)realloc(v->data, (size_t)nc);
        v->cap = nc;
    }
}

static inline void bv_push(ByteVec *v, uint8_t b) {
    if (v->len >= v->cap) {
        int32_t nc = v->cap == 0 ? 4 : v->cap * 2;
        v->data = (uint8_t *)realloc(v->data, (size_t)nc);
        v->cap = nc;
    }
    v->data[v->len++] = b;
}

static void nv_reserve(NodeVec *v, int32_t min_cap) {
    if (min_cap > v->cap) {
        int32_t nc = v->cap == 0 ? 4 : v->cap;
        while (nc < min_cap) nc *= 2;
        v->data = (JsonNode *)realloc(v->data, (size_t)nc * sizeof(JsonNode));
        v->cap = nc;
    }
}

static int32_t alloc_node(NodeVec *v, int32_t kind) {
    if (v->len >= v->cap) {
        int32_t nc = v->cap == 0 ? 4 : v->cap * 2;
        v->data = (JsonNode *)realloc(v->data, (size_t)nc * sizeof(JsonNode));
        v->cap = nc;
    }
    int32_t id = v->len++;
    v->data[id] = (JsonNode){kind, 0, 0, 0, 0, 0, -1, -1};
    return id;
}

static void append_i32(ByteVec *buf, int32_t v) {
    uint8_t digits[16];
    int32_t n = 0;
    uint32_t u;
    if (v < 0) {
        bv_push(buf, '-');
        u = (uint32_t)(0 - v);
    } else {
        u = (uint32_t)v;
    }
    if (u == 0) {
        bv_push(buf, '0');
        return;
    }
    while (u > 0 && n < 16) {
        uint32_t q = u / 10u;
        digits[n++] = (uint8_t)(48u + (u - q * 10u));
        u = q;
    }
    for (int32_t i = n - 1; i >= 0; i--) bv_push(buf, digits[i]);
}

static void append_i64(ByteVec *buf, int64_t v) {
    uint8_t digits[24];
    int32_t n = 0;
    uint64_t u;
    if (v < 0) {
        bv_push(buf, '-');
        u = (uint64_t)(0 - v);
    } else {
        u = (uint64_t)v;
    }
    if (u == 0) {
        bv_push(buf, '0');
        return;
    }
    while (u > 0 && n < 24) {
        uint64_t q = u / 10ULL;
        digits[n++] = (uint8_t)(48ULL + (u - q * 10ULL));
        u = q;
    }
    for (int32_t i = n - 1; i >= 0; i--) bv_push(buf, digits[i]);
}

static void append_span(ByteVec *dst, const ByteVec *src, int32_t off, int32_t len) {
    for (int32_t i = 0; i < len; i++) bv_push(dst, src->data[off + i]);
}

static void build_json_doc(ByteVec *buf, uint32_t *seed, int32_t item_count) {
    bv_reserve(buf, 1024);
    const char *hdr = "{\"items\":[";
    for (int i = 0; hdr[i]; i++) bv_push(buf, (uint8_t)hdr[i]);
    for (int32_t i = 0; i < item_count; i++) {
        if (i > 0) bv_push(buf, ',');
        uint32_t r1 = lcg_next(seed);
        uint32_t r2 = lcg_next(seed);
        int32_t id_val = i * 3 + (int32_t)(r1 & 7u);
        int32_t score_val = (int32_t)((r2 >> 8) & 65535u) - 12000;
        int ok_flag = ((r1 >> 16) & 1u) == 0u;
        const char *p1 = "{\"id\":";
        for (int k = 0; p1[k]; k++) bv_push(buf, (uint8_t)p1[k]);
        append_i32(buf, id_val);
        const char *p2 = ",\"name\":\"item_";
        for (int k = 0; p2[k]; k++) bv_push(buf, (uint8_t)p2[k]);
        append_i32(buf, i);
        const char *p3 = "\",\"ok\":";
        for (int k = 0; p3[k]; k++) bv_push(buf, (uint8_t)p3[k]);
        const char *bstr = ok_flag ? "true" : "false";
        for (int k = 0; bstr[k]; k++) bv_push(buf, (uint8_t)bstr[k]);
        const char *p4 = ",\"score\":";
        for (int k = 0; p4[k]; k++) bv_push(buf, (uint8_t)p4[k]);
        append_i32(buf, score_val);
        const char *p5 = ",\"tags\":[\"t";
        for (int k = 0; p5[k]; k++) bv_push(buf, (uint8_t)p5[k]);
        append_i32(buf, (int32_t)(r1 & 15u));
        const char *p6 = "\",\"t";
        for (int k = 0; p6[k]; k++) bv_push(buf, (uint8_t)p6[k]);
        append_i32(buf, (int32_t)((r2 >> 4) & 15u));
        bv_push(buf, '"'); bv_push(buf, ']'); bv_push(buf, '}');
    }
    bv_push(buf, ']'); bv_push(buf, '}');
}

static void skip_ws(const ByteVec *buf, int32_t *pos) {
    while (*pos < buf->len) {
        uint8_t c = buf->data[*pos];
        if (c == ' ' || c == '\n' || c == '\r' || c == '\t') (*pos)++;
        else return;
    }
}

static void parse_str_span(const ByteVec *buf, int32_t *pos, int32_t *out_off, int32_t *out_len) {
    (*pos)++;
    int32_t start = *pos;
    while (*pos < buf->len && buf->data[*pos] != '"') (*pos)++;
    *out_off = start;
    *out_len = *pos - start;
    if (*pos < buf->len) (*pos)++;
}

static int32_t parse_value(const ByteVec *buf, int32_t *pos, NodeVec *nodes) {
    skip_ws(buf, pos);
    if (*pos >= buf->len) return -1;
    uint8_t c = buf->data[*pos];
    if (c == '{') {
        int32_t obj_id = alloc_node(nodes, 5);
        (*pos)++;
        skip_ws(buf, pos);
        int32_t last_child = -1;
        if (*pos < buf->len && buf->data[*pos] == '}') { (*pos)++; return obj_id; }
        while (*pos < buf->len) {
            skip_ws(buf, pos);
            int32_t k_off = 0, k_len = 0;
            parse_str_span(buf, pos, &k_off, &k_len);
            skip_ws(buf, pos);
            if (*pos < buf->len && buf->data[*pos] == ':') (*pos)++;
            int32_t val_id = parse_value(buf, pos, nodes);
            if (val_id >= 0) {
                nodes->data[val_id].key_off = k_off;
                nodes->data[val_id].key_len = k_len;
                if (last_child < 0) nodes->data[obj_id].first_child = val_id;
                else nodes->data[last_child].next_sib = val_id;
                last_child = val_id;
            }
            skip_ws(buf, pos);
            if (*pos < buf->len && buf->data[*pos] == ',') (*pos)++;
            else {
                if (*pos < buf->len && buf->data[*pos] == '}') (*pos)++;
                break;
            }
        }
        return obj_id;
    } else if (c == '[') {
        int32_t arr_id = alloc_node(nodes, 4);
        (*pos)++;
        skip_ws(buf, pos);
        int32_t last_child = -1;
        if (*pos < buf->len && buf->data[*pos] == ']') { (*pos)++; return arr_id; }
        while (*pos < buf->len) {
            int32_t elem_id = parse_value(buf, pos, nodes);
            if (elem_id >= 0) {
                if (last_child < 0) nodes->data[arr_id].first_child = elem_id;
                else nodes->data[last_child].next_sib = elem_id;
                last_child = elem_id;
            }
            skip_ws(buf, pos);
            if (*pos < buf->len && buf->data[*pos] == ',') (*pos)++;
            else {
                if (*pos < buf->len && buf->data[*pos] == ']') (*pos)++;
                break;
            }
        }
        return arr_id;
    } else if (c == '"') {
        int32_t s_id = alloc_node(nodes, 3);
        int32_t s_off = 0, s_len = 0;
        parse_str_span(buf, pos, &s_off, &s_len);
        nodes->data[s_id].str_off = s_off;
        nodes->data[s_id].str_len = s_len;
        return s_id;
    } else if (c == 't') {
        int32_t b_id = alloc_node(nodes, 1);
        nodes->data[b_id].int_val = 1;
        *pos += 4;
        return b_id;
    } else if (c == 'f') {
        int32_t b_id = alloc_node(nodes, 1);
        nodes->data[b_id].int_val = 0;
        *pos += 5;
        return b_id;
    } else if (c == 'n') {
        int32_t n_id = alloc_node(nodes, 0);
        *pos += 4;
        return n_id;
    } else {
        int32_t i_id = alloc_node(nodes, 2);
        int neg = 0;
        if (*pos < buf->len && buf->data[*pos] == '-') { neg = 1; (*pos)++; }
        int64_t acc = 0;
        while (*pos < buf->len) {
            uint8_t d = buf->data[*pos];
            if (d >= '0' && d <= '9') {
                acc = acc * 10 + (int64_t)(d - '0');
                (*pos)++;
            } else break;
        }
        if (neg) acc = -acc;
        nodes->data[i_id].int_val = acc;
        return i_id;
    }
}

static void serialize_dom(const NodeVec *nodes, const ByteVec *src, int32_t id, ByteVec *out_buf) {
    int32_t k = nodes->data[id].kind;
    if (k == 0) {
        bv_push(out_buf, 'n'); bv_push(out_buf, 'u'); bv_push(out_buf, 'l'); bv_push(out_buf, 'l');
    } else if (k == 1) {
        if (nodes->data[id].int_val != 0) {
            bv_push(out_buf, 't'); bv_push(out_buf, 'r'); bv_push(out_buf, 'u'); bv_push(out_buf, 'e');
        } else {
            bv_push(out_buf, 'f'); bv_push(out_buf, 'a'); bv_push(out_buf, 'l'); bv_push(out_buf, 's'); bv_push(out_buf, 'e');
        }
    } else if (k == 2) {
        append_i64(out_buf, nodes->data[id].int_val);
    } else if (k == 3) {
        bv_push(out_buf, '"');
        append_span(out_buf, src, nodes->data[id].str_off, nodes->data[id].str_len);
        bv_push(out_buf, '"');
    } else if (k == 4) {
        bv_push(out_buf, '[');
        int32_t c = nodes->data[id].first_child;
        int first = 1;
        while (c >= 0) {
            if (!first) bv_push(out_buf, ',');
            first = 0;
            serialize_dom(nodes, src, c, out_buf);
            c = nodes->data[c].next_sib;
        }
        bv_push(out_buf, ']');
    } else {
        bv_push(out_buf, '{');
        int32_t c = nodes->data[id].first_child;
        int first = 1;
        while (c >= 0) {
            if (!first) bv_push(out_buf, ',');
            first = 0;
            bv_push(out_buf, '"');
            append_span(out_buf, src, nodes->data[c].key_off, nodes->data[c].key_len);
            bv_push(out_buf, '"');
            bv_push(out_buf, ':');
            serialize_dom(nodes, src, c, out_buf);
            c = nodes->data[c].next_sib;
        }
        bv_push(out_buf, '}');
    }
}

static uint64_t run_json_round(int32_t round_idx, uint32_t *seed) {
    ByteVec json_buf = {NULL, 0, 0};
    build_json_doc(&json_buf, seed, 500 + (round_idx & 63));
    NodeVec nodes = {NULL, 0, 0};
    nv_reserve(&nodes, 256);
    int32_t pos = 0;
    int32_t root_id = parse_value(&json_buf, &pos, &nodes);
    ByteVec out_buf = {NULL, 0, 0};
    bv_reserve(&out_buf, json_buf.len);
    if (root_id >= 0) serialize_dom(&nodes, &json_buf, root_id, &out_buf);
    uint64_t h = 14695981039346656037ULL;
    h = fnv_mix(h, (uint64_t)nodes.len);
    h = fnv_mix(h, (uint64_t)out_buf.len);
    for (int32_t i = 0; i < nodes.len; i++) {
        h = fnv_mix(h, (uint64_t)nodes.data[i].kind);
        h = fnv_mix(h, (uint64_t)nodes.data[i].int_val);
    }
    for (int32_t i = 0; i < out_buf.len; i++) {
        h = fnv_mix(h, (uint64_t)out_buf.data[i]);
    }
    free(json_buf.data);
    free(nodes.data);
    free(out_buf.data);
    return h;
}

int main(void) {
    uint32_t seed = 0xCAFEBABEu;
    uint64_t chk = 14695981039346656037ULL;
    for (int32_t r = 0; r < 40; r++) {
        chk = fnv_mix(chk, run_json_round(r, &seed));
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
