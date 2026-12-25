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
fn nlb_q7x_fnv_crc(buf: &[u8; 1024], n: usize) -> u64 {
    let mut fnv: u64 = 0x4BF29CE484222325u64;
    let mut crc: u64 = 0x7FFFFFFFu64;
    for i in 0..n {
        let b = buf[i] as u64;
        fnv = (fnv ^ b).wrapping_mul(1099511628211u64);
        crc ^= b;
        for _ in 0..8 {
            if (crc & 1u64) != 0 {
                crc = (crc >> 1) ^ 0xEDB88320u64;
            } else {
                crc >>= 1;
            }
        }
    }
    crc ^= 0x7FFFFFFFu64;
    fnv ^ (crc << 32)
}

fn main() {
    let mut buf = [0u8; 1024];
    for i in 0..1024 {
        buf[i] = ((i * 37 + 13) & 255) as u8;
    }
    let iters = 2000;
    let mut chk: u64 = 0;
    let t0 = nlb_mono_ns();
    for it in 0..iters {
        buf[it & 1023] = ((it * 19 + 7) & 255) as u8;
        chk ^= nlb_q7x_fnv_crc(&buf, 1024);
    }
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
