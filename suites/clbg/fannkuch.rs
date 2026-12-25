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
fn clbg_fannkuch_run(n: usize) -> u64 {
    let mut perm = [0i32; 16];
    let mut perm1 = [0i32; 16];
    let mut count = [0i32; 16];
    for i in 0..n {
        perm1[i] = i as i32;
    }
    let mut max_flips: i32 = 0;
    let mut checksum: i32 = 0;
    let mut perm_count: i32 = 0;
    let mut r: usize = n;
    let mut done = false;
    while !done {
        while r != 1 {
            count[r - 1] = r as i32;
            r -= 1;
        }
        for i in 0..n {
            perm[i] = perm1[i];
        }
        let mut flips: i32 = 0;
        let mut k = perm[0] as usize;
        while k != 0 {
            let k2 = (k + 1) >> 1;
            for j in 0..k2 {
                let tmp = perm[j];
                perm[j] = perm[k - j];
                perm[k - j] = tmp;
            }
            flips += 1;
            k = perm[0] as usize;
        }
        if flips > max_flips {
            max_flips = flips;
        }
        if (perm_count & 1) == 0 {
            checksum += flips;
        } else {
            checksum -= flips;
        }
        loop {
            if r == n {
                done = true;
                break;
            }
            let perm0 = perm1[0];
            for i in 0..r {
                perm1[i] = perm1[i + 1];
            }
            perm1[r] = perm0;
            count[r] -= 1;
            if count[r] > 0 {
                break;
            }
            r += 1;
        }
        perm_count += 1;
    }
    (((checksum as u32) as u64) << 32) | ((max_flips as u32) as u64)
}

fn main() {
    let t0 = nlb_mono_ns();
    let chk = clbg_fannkuch_run(10);
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
