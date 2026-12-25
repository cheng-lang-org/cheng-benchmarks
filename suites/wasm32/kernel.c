#include <stdint.h>

__attribute__((export_name("wasm_bench_run")))
uint64_t wasm_bench_run(int32_t iters) {
    uint32_t s = 0x13579BDFu;
    uint32_t h0 = 0x811C9DC5u;
    uint32_t h1 = 0x9E3779B9u;
    for (int32_t it = 0; it < iters; it++) {
        s = s * 1664525u + 1013904223u;
        h0 = (h0 ^ s) * 16777619u;
        h0 ^= (h0 >> 13) & 0x7FFFFu;
        h1 = (h1 + h0) * 0x85EBCA6Bu;
        h1 ^= (h1 >> 16) & 0xFFFFu;
    }
    return (((uint64_t)(h1 & 0x7FFFFFFFu)) << 32) | ((uint64_t)(h0 & 0x7FFFFFFFu));
}
