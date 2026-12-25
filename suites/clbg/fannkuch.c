#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static uint64_t clbg_fannkuch_run(int n) {
    int perm[16];
    int perm1[16];
    int count[16];
    for (int i = 0; i < n; i++) {
        perm1[i] = i;
    }
    int max_flips = 0;
    int checksum = 0;
    int perm_count = 0;
    int r = n;
    int done = 0;
    while (!done) {
        while (r != 1) {
            count[r - 1] = r;
            r--;
        }
        for (int i = 0; i < n; i++) {
            perm[i] = perm1[i];
        }
        int flips = 0;
        int k = perm[0];
        while (k != 0) {
            int k2 = (k + 1) >> 1;
            for (int j = 0; j < k2; j++) {
                int tmp = perm[j];
                perm[j] = perm[k - j];
                perm[k - j] = tmp;
            }
            flips++;
            k = perm[0];
        }
        if (flips > max_flips) {
            max_flips = flips;
        }
        if ((perm_count & 1) == 0) {
            checksum += flips;
        } else {
            checksum -= flips;
        }
        for (;;) {
            if (r == n) {
                done = 1;
                break;
            }
            int perm0 = perm1[0];
            for (int i = 0; i < r; i++) {
                perm1[i] = perm1[i + 1];
            }
            perm1[r] = perm0;
            count[r]--;
            if (count[r] > 0) {
                break;
            }
            r++;
        }
        perm_count++;
    }
    return ((uint64_t)(uint32_t)checksum << 32) | (uint64_t)(uint32_t)max_flips;
}

int main(void) {
    uint64_t t0 = nlb_mono_ns();
    uint64_t chk = clbg_fannkuch_run(10);
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
