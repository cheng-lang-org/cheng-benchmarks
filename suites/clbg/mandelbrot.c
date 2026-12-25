#pragma STDC FP_CONTRACT OFF
#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t clbg_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static uint64_t clbg_mandelbrot_run(uint8_t row_buf[250]) {
    const double inv_n = 2.0 / 2000.0;
    uint64_t h = 14695981039346656037ULL;
    const uint64_t prime = 1099511628211ULL;
    for (int y = 0; y < 2000; y++) {
        double ci = (double)y * inv_n - 1.0;
        int out_idx = 0;
        int bit_acc = 0;
        int bit_num = 0;
        for (int x = 0; x < 2000; x++) {
            double cr = (double)x * inv_n - 1.5;
            double zr = 0.0, zi = 0.0, tr = 0.0, ti = 0.0;
            for (int iter = 0; iter < 50 && (tr + ti <= 4.0); iter++) {
                zi = 2.0 * zr * zi + ci;
                zr = tr - ti + cr;
                tr = zr * zr;
                ti = zi * zi;
            }
            bit_acc = (bit_acc << 1) | ((tr + ti <= 4.0) ? 1 : 0);
            bit_num++;
            if (bit_num == 8) {
                row_buf[out_idx++] = (uint8_t)(bit_acc & 255);
                bit_acc = 0;
                bit_num = 0;
            }
        }
        for (int k = 0; k < 250; k++) {
            h = (h ^ (uint64_t)row_buf[k]) * prime;
        }
    }
    return h;
}

int main(void) {
    uint8_t row_buf[250];
    uint64_t t0 = clbg_mono_ns();
    uint64_t chk = clbg_mandelbrot_run(row_buf);
    uint64_t dt_ns = clbg_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt_ns);
    return 0;
}
