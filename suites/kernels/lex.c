#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

static int nlb_is_alpha(int b) {
    return (b >= 65 && b <= 90) || (b >= 97 && b <= 122) || b == 95;
}

static int nlb_is_digit(int b) {
    return b >= 48 && b <= 57;
}

__attribute__((noinline))
static uint64_t nlb_q7x_lex_scan(const uint8_t buf[4096], int n) {
    int i = 0;
    uint64_t acc = 14695981039346656037ULL;
    uint64_t tok_count = 0;
    while (i < n) {
        int ch = (int)buf[i];
        if (ch == 32 || ch == 10 || ch == 9) {
            i++;
            continue;
        }
        if (nlb_is_alpha(ch)) {
            uint64_t h = 2166136261ULL;
            while (i < n) {
                int c = (int)buf[i];
                if (!nlb_is_alpha(c) && !nlb_is_digit(c)) break;
                h = (h ^ (uint64_t)c) * 16777619ULL;
                i++;
            }
            acc = (acc ^ h) * 1099511628211ULL;
            tok_count++;
            continue;
        }
        if (nlb_is_digit(ch)) {
            uint64_t v = 0;
            while (i < n && nlb_is_digit((int)buf[i])) {
                v = v * 10ULL + (uint64_t)((int)buf[i] - 48);
                i++;
            }
            acc = (acc ^ (v + 17ULL)) * 1099511628211ULL;
            tok_count++;
            continue;
        }
        acc = (acc ^ (uint64_t)(ch + 1000)) * 1099511628211ULL;
        tok_count++;
        i++;
    }
    return acc ^ (tok_count << 32);
}

int main(void) {
    uint8_t src[4096];
    uint32_t s = 0x13579BDFU;
    for (int i = 0; i < 4096; i++) {
        s = s * 1664525U + 1013904223U;
        int r = (int)((s >> 24) & 31U);
        if (r < 6) src[i] = 32;
        else if (r < 16) src[i] = (uint8_t)(97 + (r - 6));
        else if (r < 24) src[i] = (uint8_t)(48 + (r - 16));
        else if (r == 24) src[i] = 10;
        else src[i] = (uint8_t)(40 + (r - 25));
    }
    const int iters = 500;
    uint64_t chk = 0;
    uint64_t t0 = nlb_mono_ns();
    for (int it = 0; it < iters; it++) {
        src[it & 4095] = (uint8_t)(97 + (it & 15));
        chk ^= nlb_q7x_lex_scan(src, 4096);
    }
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
