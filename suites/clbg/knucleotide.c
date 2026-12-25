#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint8_t kn_seq[500000];
static uint64_t kn_keys[1048576];
static uint32_t kn_vals[1048576];

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

static inline int clbg_kn_hash(uint64_t key, uint64_t mask) {
    uint64_t h = key * 0x9E3779B97F4A7C15ULL;
    h ^= (h >> 30);
    return (int)(h & mask);
}

__attribute__((noinline))
static void clbg_kn_count(int seq_len, int kmer_len, int cap) {
    const uint64_t empty_key = 0xFFFFFFFFFFFFFFFFULL;
    for (int ci = 0; ci < cap; ci++) {
        kn_keys[ci] = empty_key;
        kn_vals[ci] = 0;
    }
    const uint64_t cap_mask = (uint64_t)(cap - 1);
    const uint64_t key_mask = (1ULL << (kmer_len * 2)) - 1ULL;
    uint64_t key = 0;
    int i = 0;
    for (; i < kmer_len - 1; i++) {
        key = ((key << 2) | (uint64_t)kn_seq[i]) & key_mask;
    }
    for (; i < seq_len; i++) {
        key = ((key << 2) | (uint64_t)kn_seq[i]) & key_mask;
        int idx = clbg_kn_hash(key, cap_mask);
        for (;;) {
            uint64_t cur = kn_keys[idx];
            if (cur == key) {
                kn_vals[idx]++;
                break;
            }
            if (cur == empty_key) {
                kn_keys[idx] = key;
                kn_vals[idx] = 1;
                break;
            }
            idx = (idx + 1) & (cap - 1);
        }
    }
}

__attribute__((noinline))
static uint32_t clbg_kn_lookup(uint64_t key, int cap) {
    const uint64_t empty_key = 0xFFFFFFFFFFFFFFFFULL;
    const uint64_t cap_mask = (uint64_t)(cap - 1);
    int idx = clbg_kn_hash(key, cap_mask);
    for (;;) {
        uint64_t cur = kn_keys[idx];
        if (cur == key) return kn_vals[idx];
        if (cur == empty_key) return 0;
        idx = (idx + 1) & (cap - 1);
    }
}

static inline uint64_t clbg_kn_mix(uint64_t h, uint64_t x) {
    uint64_t z = h ^ (x + 0x9E3779B97F4A7C15ULL);
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    return z ^ (z >> 31);
}

__attribute__((noinline))
static uint64_t clbg_knucleotide_run(void) {
    const int seq_len = 500000;
    const int im = 139968;
    const int ia = 3877;
    const int ic = 29573;
    const double inv_im = 1.0 / 139968.0;
    int seed = 42;
    for (int i = 0; i < seq_len; i++) {
        seed = (seed * ia + ic) % im;
        double r = (double)seed * inv_im;
        uint8_t b;
        if (r < 0.3029549426680) b = 0;
        else if (r < 0.5009432431601) b = 1;
        else if (r < 0.6984905497992) b = 2;
        else b = 3;
        kn_seq[i] = b;
    }

    uint64_t chk = 0xCBF29CE484222325ULL;
    clbg_kn_count(seq_len, 1, 16384);
    chk = clbg_kn_mix(chk, (uint64_t)clbg_kn_lookup(0ULL, 16384));
    clbg_kn_count(seq_len, 2, 16384);
    chk = clbg_kn_mix(chk, (uint64_t)clbg_kn_lookup(12ULL, 16384));
    clbg_kn_count(seq_len, 3, 16384);
    chk = clbg_kn_mix(chk, (uint64_t)clbg_kn_lookup(43ULL, 16384));
    clbg_kn_count(seq_len, 4, 16384);
    chk = clbg_kn_mix(chk, (uint64_t)clbg_kn_lookup(172ULL, 16384));
    clbg_kn_count(seq_len, 6, 16384);
    chk = clbg_kn_mix(chk, (uint64_t)clbg_kn_lookup(2767ULL, 16384));
    clbg_kn_count(seq_len, 12, 1048576);
    chk = clbg_kn_mix(chk, (uint64_t)clbg_kn_lookup(11337487ULL, 1048576));
    return chk;
}

int main(void) {
    uint64_t t0 = nlb_mono_ns();
    uint64_t chk = clbg_knucleotide_run();
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
