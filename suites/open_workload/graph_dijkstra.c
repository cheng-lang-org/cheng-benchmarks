#include <stdint.h>
#include <stdio.h>

#define NUM_NODES 4096
#define OUT_DEG   6
#define NUM_EDGES (NUM_NODES * OUT_DEG)
#define HEAP_CAP  32768
#define INF_DIST  0x3FFFFFFF
#define NUM_SRCS  32
#define FNV_OFFSET 14695981039346656037ULL
#define FNV_PRIME  1099511628211ULL

static int32_t g_to[NUM_EDGES];
static int32_t g_wt[NUM_EDGES];
static int32_t g_dist[NUM_NODES];
static int32_t g_heap_d[HEAP_CAP];
static int32_t g_heap_u[HEAP_CAP];

static inline uint32_t lcg_next(uint32_t *s) {
    *s = (*s) * 1664525u + 1013904223u;
    return *s;
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * FNV_PRIME;
}

static void build_graph(void) {
    uint32_t rng = 0x13572468u;
    for (int32_t u = 0; u < NUM_NODES; u++) {
        int32_t base = u * OUT_DEG;
        for (int32_t e = 0; e < OUT_DEG; e++) {
            uint32_t r1 = lcg_next(&rng) >> 16;
            uint32_t r2 = lcg_next(&rng) >> 16;
            int32_t v;
            if (e == 0) {
                v = (u + 1) & (NUM_NODES - 1);
            } else {
                v = (int32_t)(r1 & (NUM_NODES - 1));
            }
            int32_t w = 1 + (int32_t)(r2 % 1000u);
            g_to[base + e] = v;
            g_wt[base + e] = w;
        }
    }
}

static inline void heap_push(int32_t *hsize, int32_t d, int32_t u) {
    int32_t i = *hsize;
    if (i >= HEAP_CAP) return;
    *hsize = i + 1;
    while (i > 0) {
        int32_t p = (i - 1) >> 1;
        if (g_heap_d[p] <= d) break;
        g_heap_d[i] = g_heap_d[p];
        g_heap_u[i] = g_heap_u[p];
        i = p;
    }
    g_heap_d[i] = d;
    g_heap_u[i] = u;
}

static inline void heap_pop(int32_t *hsize, int32_t *out_d, int32_t *out_u) {
    *out_d = g_heap_d[0];
    *out_u = g_heap_u[0];
    int32_t n = *hsize - 1;
    *hsize = n;
    if (n <= 0) return;
    int32_t d = g_heap_d[n];
    int32_t u = g_heap_u[n];
    int32_t i = 0;
    while (1) {
        int32_t l = (i << 1) + 1;
        if (l >= n) break;
        int32_t r = l + 1;
        int32_t best = l;
        if (r < n && g_heap_d[r] < g_heap_d[l]) {
            best = r;
        }
        if (g_heap_d[best] >= d) break;
        g_heap_d[i] = g_heap_d[best];
        g_heap_u[i] = g_heap_u[best];
        i = best;
    }
    g_heap_d[i] = d;
    g_heap_u[i] = u;
}

static uint64_t dijkstra(int32_t src) {
    for (int32_t i = 0; i < NUM_NODES; i++) {
        g_dist[i] = INF_DIST;
    }
    int32_t hsize = 0;
    g_dist[src] = 0;
    heap_push(&hsize, 0, src);
    while (hsize > 0) {
        int32_t d = 0, u = 0;
        heap_pop(&hsize, &d, &u);
        if (d > g_dist[u]) continue;
        int32_t base = u * OUT_DEG;
        for (int32_t e = 0; e < OUT_DEG; e++) {
            int32_t v = g_to[base + e];
            int32_t nd = d + g_wt[base + e];
            if (nd < g_dist[v]) {
                g_dist[v] = nd;
                heap_push(&hsize, nd, v);
            }
        }
    }
    uint64_t h = FNV_OFFSET;
    uint64_t reach = 0;
    int32_t max_d = 0;
    for (int32_t i = 0; i < NUM_NODES; i++) {
        int32_t di = g_dist[i];
        if (di < INF_DIST) {
            reach++;
            if (di > max_d) max_d = di;
            h = fnv_mix(h, (uint64_t)di);
        }
    }
    return h ^ (reach << 32) ^ (uint64_t)max_d;
}

int main(void) {
    build_graph();
    uint64_t chk = FNV_OFFSET;
    for (int32_t s = 0; s < NUM_SRCS; s++) {
        int32_t src = (s * 127 + 19) & (NUM_NODES - 1);
        uint64_t r = dijkstra(src);
        chk = fnv_mix(chk, r);
    }
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
