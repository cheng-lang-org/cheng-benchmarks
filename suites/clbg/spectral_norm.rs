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
fn clbg_mono_ns() -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        clock_gettime(6, &mut ts);
    }
    (ts.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(ts.tv_nsec as u64)
}

#[inline]
fn clbg_eval_a(i: usize, j: usize) -> f64 {
    let s = i + j;
    let denom = (s * (s + 1)) / 2 + i + 1;
    1.0 / (denom as f64)
}

#[inline(never)]
fn clbg_mul_av(v: &[f64; 1000], av: &mut [f64; 1000]) {
    for i in 0..1000 {
        let mut sum = 0.0f64;
        for j in 0..1000 {
            sum += clbg_eval_a(i, j) * v[j];
        }
        av[i] = sum;
    }
}

#[inline(never)]
fn clbg_mul_atv(v: &[f64; 1000], atv: &mut [f64; 1000]) {
    for i in 0..1000 {
        let mut sum = 0.0f64;
        for j in 0..1000 {
            sum += clbg_eval_a(j, i) * v[j];
        }
        atv[i] = sum;
    }
}

fn clbg_mul_atav(v: &[f64; 1000], atav: &mut [f64; 1000], tmp: &mut [f64; 1000]) {
    clbg_mul_av(v, tmp);
    clbg_mul_atv(tmp, atav);
}

fn main() {
    let mut u = [1.0f64; 1000];
    let mut v = [0.0f64; 1000];
    let mut tmp = [0.0f64; 1000];
    let t0 = clbg_mono_ns();
    for _ in 0..10 {
        clbg_mul_atav(&u, &mut v, &mut tmp);
        clbg_mul_atav(&v, &mut u, &mut tmp);
    }
    let mut vBv = 0.0f64;
    let mut vv = 0.0f64;
    for i in 0..1000 {
        vBv += u[i] * v[i];
        vv += v[i] * v[i];
    }
    let ans = (vBv / vv).sqrt();
    let dt_ns = clbg_mono_ns().wrapping_sub(t0);
    let chk = (ans * 1000000000.0) as i64 as u64;
    println!("CHK={}\nNS_={}", chk, dt_ns);
}
