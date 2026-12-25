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
fn nlb_q7x_qsort(arr: &mut [i32; 2048], lo0: i32, hi0: i32) {
    let mut stack_lo = [0i32; 64];
    let mut stack_hi = [0i32; 64];
    stack_lo[0] = lo0;
    stack_hi[0] = hi0;
    let mut sp: usize = 1;
    while sp > 0 {
        sp -= 1;
        let lo = stack_lo[sp];
        let hi = stack_hi[sp];
        if lo >= hi {
            continue;
        }
        let pivot = arr[((lo + hi) >> 1) as usize];
        let mut i = lo;
        let mut j = hi;
        while i <= j {
            while arr[i as usize] < pivot {
                i += 1;
            }
            while arr[j as usize] > pivot {
                j -= 1;
            }
            if i <= j {
                let tmp = arr[i as usize];
                arr[i as usize] = arr[j as usize];
                arr[j as usize] = tmp;
                i += 1;
                j -= 1;
            }
        }
        if (j - lo) > (hi - i) {
            if lo < j {
                stack_lo[sp] = lo;
                stack_hi[sp] = j;
                sp += 1;
            }
            if i < hi {
                stack_lo[sp] = i;
                stack_hi[sp] = hi;
                sp += 1;
            }
        } else {
            if i < hi {
                stack_lo[sp] = i;
                stack_hi[sp] = hi;
                sp += 1;
            }
            if lo < j {
                stack_lo[sp] = lo;
                stack_hi[sp] = j;
                sp += 1;
            }
        }
    }
}

fn main() {
    let mut arr = [0i32; 2048];
    let iters: u32 = 200;
    let mut chk: u64 = 0;
    let t0 = nlb_mono_ns();
    for it in 0..iters {
        let mut s: u32 = 0x9E3779B9u32 ^ it.wrapping_mul(2654435761u32);
        for i in 0..2048 {
            s = s.wrapping_mul(1664525u32).wrapping_add(1013904223u32);
            arr[i] = (s & 0x7FFFFFFFu32) as i32;
        }
        nlb_q7x_qsort(&mut arr, 0, 2047);
        chk ^= (arr[0] as u64)
            .wrapping_add((arr[1024] as u64).wrapping_mul(3))
            .wrapping_add((arr[2047] as u64).wrapping_mul(7));
    }
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
