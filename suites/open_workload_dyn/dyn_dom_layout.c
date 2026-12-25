#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

typedef struct {
    int32_t *data;
    int32_t len;
    int32_t cap;
} I32Vec;

typedef struct {
    uint8_t *data;
    int32_t len;
    int32_t cap;
} U8Vec;

static inline void i32_push(I32Vec *v, int32_t val) {
    if (v->len >= v->cap) {
        int32_t nc = v->cap == 0 ? 4 : v->cap * 2;
        v->data = (int32_t *)realloc(v->data, (size_t)nc * sizeof(int32_t));
        v->cap = nc;
    }
    v->data[v->len++] = val;
}

static inline void u8_push(U8Vec *v, uint8_t val) {
    if (v->len >= v->cap) {
        int32_t nc = v->cap == 0 ? 4 : v->cap * 2;
        v->data = (uint8_t *)realloc(v->data, (size_t)nc * sizeof(uint8_t));
        v->cap = nc;
    }
    v->data[v->len++] = val;
}

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * 1099511628211ULL;
}

static inline int32_t clamp_i32(int32_t v, int32_t lo, int32_t hi) {
    if (v < lo) return lo;
    if (v > hi) return hi;
    return v;
}

typedef struct {
    I32Vec parent, first_child, last_child, next_sib, display;
    I32Vec pref_w, pref_h, min_w, max_w, flex_grow, pad, margin;
    I32Vec x, y, w, h;
    U8Vec dirty;
} DomTree;

static int32_t add_node(DomTree *t, int32_t p, int32_t disp, int32_t pw, int32_t ph, int32_t fg, int32_t pd, int32_t mg) {
    int32_t id = t->parent.len;
    i32_push(&t->parent, p);
    i32_push(&t->first_child, -1);
    i32_push(&t->last_child, -1);
    i32_push(&t->next_sib, -1);
    i32_push(&t->display, disp);
    i32_push(&t->pref_w, pw);
    i32_push(&t->pref_h, ph);
    i32_push(&t->min_w, pw / 2);
    i32_push(&t->max_w, pw * 3 + 64);
    i32_push(&t->flex_grow, fg);
    i32_push(&t->pad, pd);
    i32_push(&t->margin, mg);
    i32_push(&t->x, 0);
    i32_push(&t->y, 0);
    i32_push(&t->w, pw);
    i32_push(&t->h, ph);
    u8_push(&t->dirty, 1);
    if (p >= 0) {
        if (t->first_child.data[p] < 0) t->first_child.data[p] = id;
        else t->next_sib.data[t->last_child.data[p]] = id;
        t->last_child.data[p] = id;
    }
    return id;
}

static void build_tree(DomTree *t) {
    uint32_t rng = 0x9E3779B9u;
    int32_t root = add_node(t, -1, 2, 1280, 720, 0, 8, 0);
    for (int s = 0; s < 20 && t->parent.len < 12000; s++) {
        (void)((lcg_next(&rng) >> 16) & 0xFFFFu);
        int32_t sec = add_node(t, root, 2, 1264, 120, 1, 6, 4);
        for (int r = 0; r < 10 && t->parent.len < 12000; r++) {
            uint32_t rr = (lcg_next(&rng) >> 16) & 0xFFFFu;
            int32_t rdisp = ((rr & 1u) == 0u) ? 1 : 0;
            int32_t row = add_node(t, sec, rdisp, 1240, 48, 1, 4, 2);
            for (int c = 0; c < 6 && t->parent.len < 12000; c++) {
                uint32_t rc = (lcg_next(&rng) >> 16) & 0xFFFFu;
                int32_t card = add_node(t, row, 2, 180 + (int32_t)(rc & 63u), 36, 1 + (int32_t)(rc & 3u), 4, 2);
                for (int l = 0; l < 8 && t->parent.len < 12000; l++) {
                    uint32_t rl = (lcg_next(&rng) >> 16) & 0xFFFFu;
                    (void)add_node(t, card, 0, 40 + (int32_t)(rl & 127u), 16 + (int32_t)(rl & 15u), (int32_t)(rl & 1u), 2, 1);
                }
            }
        }
    }
    while (t->parent.len < 12000) {
        uint32_t rl = (lcg_next(&rng) >> 16) & 0xFFFFu;
        (void)add_node(t, root, 0, 64 + (int32_t)(rl & 63u), 20, 0, 2, 1);
    }
}

static int32_t collect_dirty(const DomTree *t, I32Vec *order, I32Vec *stack) {
    if (t->dirty.data[0] == 0) return 0;
    order->len = 0;
    stack->len = 0;
    i32_push(stack, 0);
    while (stack->len > 0) {
        int32_t u = stack->data[--stack->len];
        i32_push(order, u);
        int32_t c = t->first_child.data[u];
        while (c >= 0) {
            if (t->dirty.data[c] != 0) i32_push(stack, c);
            c = t->next_sib.data[c];
        }
    }
    return order->len;
}

static void layout_dirty_pass(DomTree *t, I32Vec *order, I32Vec *stack) {
    int32_t n = collect_dirty(t, order, stack);
    for (int32_t i = n - 1; i >= 0; i--) {
        int32_t u = order->data[i];
        int32_t fc = t->first_child.data[u];
        if (fc < 0) {
            t->w.data[u] = clamp_i32(t->pref_w.data[u], t->min_w.data[u], t->max_w.data[u]);
            t->h.data[u] = t->pref_h.data[u];
        } else {
            int32_t pad2 = t->pad.data[u] * 2;
            int32_t disp = t->display.data[u];
            int32_t sum_w = 0, max_w = 0, sum_h = 0, max_h = 0;
            int32_t c = fc;
            while (c >= 0) {
                int32_t m2 = t->margin.data[c] * 2;
                int32_t cw = t->w.data[c] + m2;
                int32_t ch = t->h.data[c] + m2;
                sum_w += cw;
                if (cw > max_w) max_w = cw;
                sum_h += ch;
                if (ch > max_h) max_h = ch;
                c = t->next_sib.data[c];
            }
            if (disp == 1) {
                t->w.data[u] = clamp_i32(sum_w + pad2, t->min_w.data[u], t->max_w.data[u]);
                t->h.data[u] = max_h + pad2;
            } else {
                t->w.data[u] = clamp_i32(max_w + pad2, t->min_w.data[u], t->max_w.data[u]);
                t->h.data[u] = sum_h + pad2;
            }
        }
    }
    for (int32_t j = 0; j < n; j++) {
        int32_t u = order->data[j];
        int32_t fc = t->first_child.data[u];
        if (fc < 0) { t->dirty.data[u] = 0; continue; }
        int32_t p = t->pad.data[u];
        int32_t inner_x = t->x.data[u] + p;
        int32_t inner_y = t->y.data[u] + p;
        int32_t inner_w = t->w.data[u] - p * 2; if (inner_w < 0) inner_w = 0;
        int32_t inner_h = t->h.data[u] - p * 2; if (inner_h < 0) inner_h = 0;
        int32_t disp = t->display.data[u];
        if (disp == 1) {
            int32_t total_grow = 0, used_w = 0, c = fc;
            while (c >= 0) {
                used_w += t->w.data[c] + t->margin.data[c] * 2;
                total_grow += t->flex_grow.data[c];
                c = t->next_sib.data[c];
            }
            int32_t remain = inner_w - used_w;
            int32_t cx = inner_x;
            c = fc;
            while (c >= 0) {
                int32_t m = t->margin.data[c];
                int32_t grow_add = 0;
                if (remain > 0 && total_grow > 0 && t->flex_grow.data[c] > 0) {
                    grow_add = (remain * t->flex_grow.data[c]) / total_grow;
                }
                t->x.data[c] = cx + m;
                t->y.data[c] = inner_y + m;
                t->w.data[c] = clamp_i32(t->w.data[c] + grow_add, t->min_w.data[c], t->max_w.data[c]);
                cx += t->w.data[c] + m * 2;
                c = t->next_sib.data[c];
            }
        } else {
            int32_t total_grow = 0, used_h = 0, c = fc;
            while (c >= 0) {
                used_h += t->h.data[c] + t->margin.data[c] * 2;
                total_grow += t->flex_grow.data[c];
                c = t->next_sib.data[c];
            }
            int32_t remain = inner_h - used_h;
            int32_t cy = inner_y;
            c = fc;
            while (c >= 0) {
                int32_t m = t->margin.data[c];
                int32_t grow_add = 0;
                if (remain > 0 && total_grow > 0 && t->flex_grow.data[c] > 0 && disp == 2) {
                    grow_add = (remain * t->flex_grow.data[c]) / total_grow;
                }
                t->x.data[c] = inner_x + m;
                t->y.data[c] = cy + m;
                t->h.data[c] += grow_add;
                if (t->w.data[c] > inner_w - m * 2 && inner_w > m * 2) {
                    t->w.data[c] = inner_w - m * 2;
                }
                cy += t->h.data[c] + m * 2;
                c = t->next_sib.data[c];
            }
        }
        t->dirty.data[u] = 0;
    }
}

static void mark_dirty_up(DomTree *t, int32_t id) {
    int32_t cur = id;
    while (cur >= 0 && t->dirty.data[cur] == 0) {
        t->dirty.data[cur] = 1;
        cur = t->parent.data[cur];
    }
}

int main(void) {
    DomTree t = {0};
    I32Vec order = {0}, stack = {0};
    build_tree(&t);
    uint32_t rng = 0xDEADBEEFu;
    uint64_t chk = 14695981039346656037ULL;
    for (int frame = 0; frame < 24; frame++) {
        if (frame > 0) {
            for (int a = 0; a < 100; a++) {
                uint32_t r0 = (lcg_next(&rng) >> 16) & 0xFFFFu;
                int32_t p_id = (int32_t)(r0 % (uint32_t)t.parent.len);
                (void)add_node(&t, p_id, 0, 48 + (int32_t)(r0 & 63u), 20 + (int32_t)((r0 >> 4) & 15u), 1, 2, 1);
                mark_dirty_up(&t, p_id);
            }
            for (int m = 0; m < 500; m++) {
                uint32_t r = (lcg_next(&rng) >> 16) & 0xFFFFu;
                int32_t id = (int32_t)(r % (uint32_t)t.parent.len);
                t.pref_w.data[id] = 32 + (int32_t)((r >> 3) & 255u);
                t.pref_h.data[id] = 12 + (int32_t)((r >> 6) & 63u);
                mark_dirty_up(&t, id);
            }
        }
        layout_dirty_pass(&t, &order, &stack);
        uint64_t fh = 14695981039346656037ULL;
        for (int32_t i = 0; i < t.parent.len; i++) {
            uint64_t pack = (uint64_t)(uint32_t)t.x.data[i]
                ^ ((uint64_t)(uint32_t)t.y.data[i] << 16)
                ^ ((uint64_t)(uint32_t)t.w.data[i] << 32)
                ^ ((uint64_t)(uint32_t)t.h.data[i] << 48);
            fh = fnv_mix(fh, pack);
        }
        chk = fnv_mix(chk, fh);
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    free(t.parent.data); free(t.first_child.data); free(t.last_child.data); free(t.next_sib.data);
    free(t.display.data); free(t.pref_w.data); free(t.pref_h.data); free(t.min_w.data);
    free(t.max_w.data); free(t.flex_grow.data); free(t.pad.data); free(t.margin.data);
    free(t.x.data); free(t.y.data); free(t.w.data); free(t.h.data); free(t.dirty.data);
    free(order.data); free(stack.data);
    return 0;
}
