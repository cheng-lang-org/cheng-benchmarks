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

#[inline(always)]
fn nlb_is_alpha(b: i32) -> bool {
    (b >= 65 && b <= 90) || (b >= 97 && b <= 122) || b == 95
}

#[inline(always)]
fn nlb_is_digit(b: i32) -> bool {
    b >= 48 && b <= 57
}

#[inline(never)]
fn nlb_q7x_lex_scan(buf: &[u8; 4096], n: usize) -> u64 {
    let mut i: usize = 0;
    let mut acc: u64 = 14695981039346656037u64;
    let mut tok_count: u64 = 0;
    while i < n {
        let ch = buf[i] as i32;
        if ch == 32 || ch == 10 || ch == 9 {
            i += 1;
            continue;
        }
        if nlb_is_alpha(ch) {
            let mut h: u64 = 2166136261u64;
            while i < n {
                let c = buf[i] as i32;
                if !nlb_is_alpha(c) && !nlb_is_digit(c) {
                    break;
                }
                h = (h ^ (c as u64)).wrapping_mul(16777619u64);
                i += 1;
            }
            acc = (acc ^ h).wrapping_mul(1099511628211u64);
            tok_count += 1;
            continue;
        }
        if nlb_is_digit(ch) {
            let mut v: u64 = 0;
            while i < n && nlb_is_digit(buf[i] as i32) {
                v = v.wrapping_mul(10).wrapping_add((buf[i] as i32 - 48) as u64);
                i += 1;
            }
            acc = (acc ^ v.wrapping_add(17)).wrapping_mul(1099511628211u64);
            tok_count += 1;
            continue;
        }
        acc = (acc ^ ((ch + 1000) as u64)).wrapping_mul(1099511628211u64);
        tok_count += 1;
        i += 1;
    }
    acc ^ (tok_count << 32)
}

fn main() {
    let mut src = [0u8; 4096];
    let mut s: u32 = 0x13579BDFu32;
    for i in 0..4096 {
        s = s.wrapping_mul(1664525u32).wrapping_add(1013904223u32);
        let r = ((s >> 24) & 31u32) as i32;
        src[i] = if r < 6 {
            32
        } else if r < 16 {
            (97 + (r - 6)) as u8
        } else if r < 24 {
            (48 + (r - 16)) as u8
        } else if r == 24 {
            10
        } else {
            (40 + (r - 25)) as u8
        };
    }
    let iters = 500;
    let mut chk: u64 = 0;
    let t0 = nlb_mono_ns();
    for it in 0..iters {
        src[it & 4095] = (97 + (it & 15)) as u8;
        chk ^= nlb_q7x_lex_scan(&src, 4096);
    }
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
