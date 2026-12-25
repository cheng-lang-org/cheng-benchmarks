#include <stdint.h>
#include <stdio.h>
#include <time.h>

static int32_t bt_left[131072];
static int32_t bt_right[131072];

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static int32_t clbg_bt_build(int32_t *pool_top, int32_t depth) {
    int32_t root = *pool_top;
    int32_t next = *pool_top + 1;
    int32_t stk_node[64];
    int32_t stk_depth[64];
    stk_node[0] = root;
    stk_depth[0] = depth;
    int32_t sp = 1;
    while (sp > 0) {
        sp--;
        int32_t node = stk_node[sp];
        int32_t d = stk_depth[sp];
        if (d <= 0) {
            bt_left[node] = -1;
            bt_right[node] = -1;
        } else {
            int32_t l = next;
            int32_t r = next + 1;
            next += 2;
            bt_left[node] = l;
            bt_right[node] = r;
            stk_node[sp] = r;
            stk_depth[sp] = d - 1;
            sp++;
            stk_node[sp] = l;
            stk_depth[sp] = d - 1;
            sp++;
        }
    }
    *pool_top = next;
    return root;
}

__attribute__((noinline))
static int32_t clbg_bt_check(int32_t root) {
    int32_t stk[64];
    stk[0] = root;
    int32_t sp = 1;
    int32_t acc = 0;
    while (sp > 0) {
        sp--;
        int32_t n = stk[sp];
        acc++;
        int32_t l = bt_left[n];
        if (l >= 0) {
            stk[sp] = l;
            sp++;
            stk[sp] = bt_right[n];
            sp++;
        }
    }
    return acc;
}

static inline uint64_t clbg_bt_mix(uint64_t h, uint64_t x) {
    uint64_t z = h ^ (x + 0x9E3779B97F4A7C15ULL);
    z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ULL;
    z = (z ^ (z >> 27)) * 0x94D049BB133111EBULL;
    return z ^ (z >> 31);
}

__attribute__((noinline))
static uint64_t clbg_binary_trees_run(void) {
    const int32_t min_depth = 4;
    const int32_t max_depth = 15;
    const int32_t stretch_depth = max_depth + 1;
    uint64_t chk = 0xCBF29CE484222325ULL;
    int32_t pool_top = 0;
    int32_t stretch_root = clbg_bt_build(&pool_top, stretch_depth);
    int32_t stretch_chk = clbg_bt_check(stretch_root);
    chk = clbg_bt_mix(chk, (uint64_t)stretch_chk);
    pool_top = 0;
    int32_t long_root = clbg_bt_build(&pool_top, max_depth);
    int32_t long_base = pool_top;
    for (int32_t depth = min_depth; depth <= max_depth; depth += 2) {
        int32_t iterations = 1 << (max_depth - depth + min_depth);
        int32_t check_sum = 0;
        for (int32_t it = 0; it < iterations; it++) {
            pool_top = long_base;
            int32_t r = clbg_bt_build(&pool_top, depth);
            check_sum += clbg_bt_check(r);
        }
        chk = clbg_bt_mix(chk, ((uint64_t)iterations << 32) | (uint64_t)(uint32_t)check_sum);
    }
    int32_t long_chk = clbg_bt_check(long_root);
    chk = clbg_bt_mix(chk, (uint64_t)long_chk);
    return chk;
}

int main(void) {
    uint64_t t0 = nlb_mono_ns();
    uint64_t chk = clbg_binary_trees_run();
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
