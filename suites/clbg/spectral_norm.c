#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t clbg_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

static double clbg_eval_a(int i, int j) {
    int s = i + j;
    int denom = (s * (s + 1)) / 2 + i + 1;
    return 1.0 / (double)denom;
}

__attribute__((noinline))
static void clbg_mul_av(const double v[1000], double av[1000]) {
    for (int i = 0; i < 1000; i++) {
        double sum = 0.0;
        for (int j = 0; j < 1000; j++) {
            sum += clbg_eval_a(i, j) * v[j];
        }
        av[i] = sum;
    }
}

__attribute__((noinline))
static void clbg_mul_atv(const double v[1000], double atv[1000]) {
    for (int i = 0; i < 1000; i++) {
        double sum = 0.0;
        for (int j = 0; j < 1000; j++) {
            sum += clbg_eval_a(j, i) * v[j];
        }
        atv[i] = sum;
    }
}

static void clbg_mul_atav(const double v[1000], double atav[1000], double tmp[1000]) {
    clbg_mul_av(v, tmp);
    clbg_mul_atv(tmp, atav);
}

int main(void) {
    double u[1000];
    double v[1000];
    double tmp[1000];
    for (int i = 0; i < 1000; i++) {
        u[i] = 1.0;
    }
    uint64_t t0 = clbg_mono_ns();
    for (int it = 0; it < 10; it++) {
        clbg_mul_atav(u, v, tmp);
        clbg_mul_atav(v, u, tmp);
    }
    double vBv = 0.0;
    double vv = 0.0;
    for (int i = 0; i < 1000; i++) {
        vBv += u[i] * v[i];
        vv += v[i] * v[i];
    }
    double ans = sqrt(vBv / vv);
    uint64_t dt_ns = clbg_mono_ns() - t0;
    uint64_t chk = (uint64_t)(int64_t)(ans * 1000000000.0);
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt_ns);
    return 0;
}
