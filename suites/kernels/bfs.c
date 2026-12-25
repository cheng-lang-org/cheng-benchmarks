#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static uint64_t nlb_q7x_bfs(const int32_t edges[4096], int32_t start) {
    int32_t dist[1024];
    int32_t queue[1024];
    for (int i = 0; i < 1024; i++) dist[i] = -1;
    int head = 0, tail = 0;
    dist[start] = 0;
    queue[tail++] = start;
    while (head < tail) {
        int32_t u = queue[head++];
        int32_t d = dist[u] + 1;
        int base = u << 2;
        for (int k = 0; k < 4; k++) {
            int32_t v = edges[base + k];
            if (dist[v] < 0) {
                dist[v] = d;
                queue[tail++] = v;
            }
        }
    }
    uint64_t sum = 0;
    for (int i = 0; i < 1024; i++) {
        if (dist[i] >= 0) sum += (uint64_t)dist[i] * (uint64_t)(i + 1);
    }
    return sum;
}

int main(void) {
    int32_t edges[4096];
    uint32_t s = 0x2468ACE1U;
    for (int i = 0; i < 4096; i++) {
        s = s * 1664525U + 1013904223U;
        edges[i] = (int32_t)((s >> 16) & 1023U);
    }
    const int iters = 500;
    uint64_t chk = 0;
    uint64_t t0 = nlb_mono_ns();
    for (int it = 0; it < iters; it++) {
        chk ^= nlb_q7x_bfs(edges, it & 1023);
    }
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
