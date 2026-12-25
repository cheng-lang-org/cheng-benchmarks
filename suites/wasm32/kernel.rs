#![no_std]

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn wasm_bench_run(iters: i32) -> u64 {
    let mut s: u32 = 0x13579BDF;
    let mut h0: u32 = 0x811C9DC5;
    let mut h1: u32 = 0x9E3779B9;
    let mut it: i32 = 0;
    while it < iters {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        h0 = (h0 ^ s).wrapping_mul(16777619);
        h0 ^= (h0 >> 13) & 0x7FFFF;
        h1 = h1.wrapping_add(h0).wrapping_mul(0x85EBCA6B);
        h1 ^= (h1 >> 16) & 0xFFFF;
        it += 1;
    }
    (((h1 & 0x7FFFFFFF) as u64) << 32) | ((h0 & 0x7FFFFFFF) as u64)
}
