#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static uint64_t nlb_q7x_fnv_crc(const uint8_t buf[1024], int n) {
    uint64_t fnv = 0x4BF29CE484222325ULL;
    uint64_t crc = 0x7FFFFFFFULL;
    for (int i = 0; i < n; i++) {
        uint64_t b = (uint64_t)buf[i];
        fnv = (fnv ^ b) * 1099511628211ULL;
        crc ^= b;
        for (int bit = 0; bit < 8; bit++) {
            if (crc & 1ULL) {
                crc = (crc >> 1) ^ 0xEDB88320ULL;
            } else {
                crc = crc >> 1;
            }
        }
    }
    crc ^= 0x7FFFFFFFULL;
    return fnv ^ (crc << 32);
}

int main(void) {
    uint8_t buf[1024];
    for (int i = 0; i < 1024; i++) {
        buf[i] = (uint8_t)((i * 37 + 13) & 255);
    }
    const int iters = 2000;
    uint64_t chk = 0;
    uint64_t t0 = nlb_mono_ns();
    for (int it = 0; it < iters; it++) {
        buf[it & 1023] = (uint8_t)((it * 19 + 7) & 255);
        chk ^= nlb_q7x_fnv_crc(buf, 1024);
    }
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
