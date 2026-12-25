#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static uint64_t nlb_q7x_alloc_churn(int iters) {
    uint64_t chk = 0;
    for (int it = 0; it < iters; it++) {
        int sz = 32 + (((it * 37) + (it & 15) * 13) & 448);
        void *p = malloc((size_t)sz);
        asm volatile("" : : "r"(p) : "memory");
        if (p != NULL) {
            chk ^= (uint64_t)sz * (uint64_t)(it + 1);
            free(p);
        }
    }
    return chk;
}

int main(void) {
    const int iters = 100000;
    uint64_t t0 = nlb_mono_ns();
    uint64_t chk = nlb_q7x_alloc_churn(iters);
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
