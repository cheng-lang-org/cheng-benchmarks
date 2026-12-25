#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static double nlb_q7x_f64_dot(const double a[1024], const double b[1024]) {
    double s0 = 0.0;
    double s1 = 0.0;
    double s2 = 0.0;
    double s3 = 0.0;
    for (int i = 0; i < 1024; i += 4) {
        s0 += a[i] * b[i];
        s1 += a[i + 1] * b[i + 1];
        s2 += a[i + 2] * b[i + 2];
        s3 += a[i + 3] * b[i + 3];
    }
    return (s0 + s1) + (s2 + s3);
}

int main(void) {
    double a[1024];
    double b[1024];
    uint32_t s = 0x12345678U;
    for (int i = 0; i < 1024; i++) {
        s = s * 1664525U + 1013904223U;
        a[i] = (double)((int32_t)((s >> 16) & 255U) - 128) * 0.00390625;
    }
    for (int i = 0; i < 1024; i++) {
        s = s * 1664525U + 1013904223U;
        b[i] = (double)((int32_t)((s >> 16) & 255U) - 128) * 0.00390625;
    }
    const int iters = 40000;
    uint64_t chk = 0;
    uint64_t t0 = nlb_mono_ns();
    for (int it = 0; it < iters; it++) {
        a[it & 1023] = (double)(((it * 13 + 5) & 255) - 128) * 0.00390625;
        double dot = nlb_q7x_f64_dot(a, b);
        uint64_t bits = 0;
        memcpy(&bits, &dot, 8);
        chk ^= bits;
    }
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
