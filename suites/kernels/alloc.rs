#![allow(non_snake_case)]

use std::alloc::{alloc, dealloc, Layout};
use std::hint::black_box;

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
fn nlb_q7x_alloc_churn(iters: usize) -> u64 {
    let mut chk: u64 = 0;
    for it in 0..iters {
        let sz = 32 + (((it * 37) + (it & 15) * 13) & 448);
        unsafe {
            let layout = Layout::from_size_align_unchecked(sz, 16);
            let p = alloc(layout);
            black_box(p);
            if !p.is_null() {
                chk ^= (sz as u64).wrapping_mul((it + 1) as u64);
                dealloc(p, layout);
            }
        }
    }
    chk
}

fn main() {
    let iters = 100000;
    let t0 = nlb_mono_ns();
    let chk = nlb_q7x_alloc_churn(iters);
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
