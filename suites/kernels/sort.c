#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static void nlb_q7x_qsort(int32_t arr[2048], int lo0, int hi0) {
    int stack_lo[64];
    int stack_hi[64];
    stack_lo[0] = lo0;
    stack_hi[0] = hi0;
    int sp = 1;
    while (sp > 0) {
        sp--;
        int lo = stack_lo[sp];
        int hi = stack_hi[sp];
        if (lo >= hi) continue;
        int32_t pivot = arr[(lo + hi) >> 1];
        int i = lo;
        int j = hi;
        while (i <= j) {
            while (arr[i] < pivot) i++;
            while (arr[j] > pivot) j--;
            if (i <= j) {
                int32_t tmp = arr[i];
                arr[i] = arr[j];
                arr[j] = tmp;
                i++;
                j--;
            }
        }
        if ((j - lo) > (hi - i)) {
            if (lo < j) { stack_lo[sp] = lo; stack_hi[sp] = j; sp++; }
            if (i < hi) { stack_lo[sp] = i; stack_hi[sp] = hi; sp++; }
        } else {
            if (i < hi) { stack_lo[sp] = i; stack_hi[sp] = hi; sp++; }
            if (lo < j) { stack_lo[sp] = lo; stack_hi[sp] = j; sp++; }
        }
    }
}

int main(void) {
    int32_t arr[2048];
    const int iters = 200;
    uint64_t chk = 0;
    uint64_t t0 = nlb_mono_ns();
    for (int it = 0; it < iters; it++) {
        uint32_t s = 0x9E3779B9U ^ (uint32_t)(it * 2654435761U);
        for (int i = 0; i < 2048; i++) {
            s = s * 1664525U + 1013904223U;
            arr[i] = (int32_t)(s & 0x7FFFFFFFU);
        }
        nlb_q7x_qsort(arr, 0, 2047);
        chk ^= ((uint64_t)arr[0] + (uint64_t)arr[1024] * 3ULL + (uint64_t)arr[2047] * 7ULL);
    }
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
