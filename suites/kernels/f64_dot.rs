#![allow(non_snake_case)]

#[repr(C)]
struct Timespec {
    tv_sec: i64,
    tv_nsec: i64,
}

extern "C" {
    fn clock_gettime(clk_id: i32, tp: *mut Timespec) -> i32;
}

#[inline]
fn nlb_mono_ns() -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        clock_gettime(6, &mut ts);
    }
    (ts.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(ts.tv_nsec as u64)
}

#[inline(never)]
fn nlb_q7x_f64_dot(a: &[f64; 1024], b: &[f64; 1024]) -> u64 {
    let mut s0: f64 = 0.0;
    let mut s1: f64 = 0.0;
    let mut s2: f64 = 0.0;
    let mut s3: f64 = 0.0;
    let mut i: usize = 0;
    while i < 1024 {
        s0 += a[i] * b[i];
        s1 += a[i + 1] * b[i + 1];
        s2 += a[i + 2] * b[i + 2];
        s3 += a[i + 3] * b[i + 3];
        i += 4;
    }
    ((s0 + s1) + (s2 + s3)).to_bits()
}

fn main() {
    let mut a = [0.0f64; 1024];
    let mut b = [0.0f64; 1024];
    let mut s: u32 = 0x12345678u32;
    for i in 0..1024 {
        s = s.wrapping_mul(1664525u32).wrapping_add(1013904223u32);
        let v = (((s >> 16) & 255u32) as i32) - 128;
        a[i] = (v as f64) * 0.00390625;
    }
    for i in 0..1024 {
        s = s.wrapping_mul(1664525u32).wrapping_add(1013904223u32);
        let v = (((s >> 16) & 255u32) as i32) - 128;
        b[i] = (v as f64) * 0.00390625;
    }
    let iters = 40000;
    let mut chk: u64 = 0;
    let t0 = nlb_mono_ns();
    for it in 0..iters {
        let v = (((it * 13 + 5) & 255) as i32) - 128;
        a[it & 1023] = (v as f64) * 0.00390625;
        chk ^= nlb_q7x_f64_dot(&a, &b);
    }
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
