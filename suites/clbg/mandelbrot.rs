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

#[inline(never)]
fn clbg_mandelbrot_run(row_buf: &mut [u8; 250]) -> u64 {
    let inv_n = 2.0f64 / 2000.0f64;
    let mut h: u64 = 14695981039346656037u64;
    let prime: u64 = 1099511628211u64;
    for y in 0..2000 {
        let ci = (y as f64) * inv_n - 1.0;
        let mut out_idx = 0usize;
        let mut bit_acc: u32 = 0;
        let mut bit_num: u32 = 0;
        for x in 0..2000 {
            let cr = (x as f64) * inv_n - 1.5;
            let mut zr = 0.0f64;
            let mut zi = 0.0f64;
            let mut tr = 0.0f64;
            let mut ti = 0.0f64;
            let mut iter = 0;
            while iter < 50 && (tr + ti <= 4.0) {
                zi = 2.0 * zr * zi + ci;
                zr = tr - ti + cr;
                tr = zr * zr;
                ti = zi * zi;
                iter += 1;
            }
            bit_acc = (bit_acc << 1) | if tr + ti <= 4.0 { 1 } else { 0 };
            bit_num += 1;
            if bit_num == 8 {
                row_buf[out_idx] = (bit_acc & 255) as u8;
                out_idx += 1;
                bit_acc = 0;
                bit_num = 0;
            }
        }
        for k in 0..250 {
            h = (h ^ (row_buf[k] as u64)).wrapping_mul(prime);
        }
    }
    h
}

fn main() {
    let mut row_buf = [0u8; 250];
    let t0 = clbg_mono_ns();
    let chk = clbg_mandelbrot_run(&mut row_buf);
    let dt_ns = clbg_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt_ns);
}
