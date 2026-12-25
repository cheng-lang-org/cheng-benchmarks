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
fn clbg_fasta_fill_random(
    fasta_buf: &mut [u8],
    start_pos: usize,
    count: usize,
    seed: &mut i32,
    chars: &[u8; 16],
    probs: &[f64; 16],
    tbl_len: usize,
) {
    let im: i32 = 139968;
    let ia: i32 = 3877;
    let ic: i32 = 29573;
    let inv_im: f64 = 1.0 / 139968.0;
    let mut s = *seed;
    for i in 0..count {
        s = (s * ia + ic) % im;
        let r = (s as f64) * inv_im;
        let mut j = 0usize;
        while j < tbl_len - 1 {
            if r < probs[j] {
                break;
            }
            j += 1;
        }
        fasta_buf[start_pos + i] = chars[j];
    }
    *seed = s;
}

#[inline(never)]
fn clbg_fasta_run(fasta_buf: &mut [u8]) -> u64 {
    let alu_str = b"GGCCGGGCGCGGTGGCTCACGCCTGTAATCCCAGCACTTTGGGAGGCCGAGGCGGGCGGATCACCTGAGGTCAGGAGTTCGAGACCAGCCTGGCCAACATGGTGAAACCCCGTCTCTACTAAAAATACAAAAATTAGCCGGGCGTGGTGGCGCGCGCCTGTAATCCCAGCTACTCGGGAGGCTGAGGCAGGAGAATCGCTTGAACCCGGGAGGCGGAGGTTGCAGTGAGCCGAGATCGCGCCACTGCACTCCAGCCTGGGCGACAGAGCGAGACTCCGTCTCAAAAA";
    let alu_len = alu_str.len();
    let mut pos: usize = 0;
    let n1: usize = 500000;
    let mut ai: usize = 0;
    for _ in 0..n1 {
        fasta_buf[pos] = alu_str[ai];
        pos += 1;
        ai += 1;
        if ai >= alu_len {
            ai = 0;
        }
    }

    let iub_chars: [u8; 16] = [b'a',b'c',b'g',b't',b'B',b'D',b'H',b'K',b'M',b'N',b'R',b'S',b'V',b'W',b'Y',0];
    let iub_probs: [f64; 16] = [0.27,0.39,0.51,0.78,0.80,0.82,0.84,0.86,0.88,0.90,0.92,0.94,0.96,0.98,1.00,1.00];

    let hs_chars: [u8; 16] = [b'a',b'c',b'g',b't',0,0,0,0,0,0,0,0,0,0,0,0];
    let hs_probs: [f64; 16] = [0.3029549426680, 0.5009432431601, 0.6984905497992, 1.0000000000000,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0,0.0];

    let mut seed: i32 = 42;
    let n2: usize = 1000000;
    clbg_fasta_fill_random(fasta_buf, pos, n2, &mut seed, &iub_chars, &iub_probs, 15);
    pos += n2;
    let n3: usize = 1000000;
    clbg_fasta_fill_random(fasta_buf, pos, n3, &mut seed, &hs_chars, &hs_probs, 4);
    pos += n3;

    let mut comp = [0u8; 256];
    for ci in 0..256 {
        comp[ci] = ci as u8;
    }
    comp[b'A' as usize] = b'T'; comp[b'a' as usize] = b'T';
    comp[b'T' as usize] = b'A'; comp[b't' as usize] = b'A';
    comp[b'U' as usize] = b'A'; comp[b'u' as usize] = b'A';
    comp[b'C' as usize] = b'G'; comp[b'c' as usize] = b'G';
    comp[b'G' as usize] = b'C'; comp[b'g' as usize] = b'C';
    comp[b'M' as usize] = b'K'; comp[b'm' as usize] = b'K';
    comp[b'K' as usize] = b'M'; comp[b'k' as usize] = b'M';
    comp[b'R' as usize] = b'Y'; comp[b'r' as usize] = b'Y';
    comp[b'Y' as usize] = b'R'; comp[b'y' as usize] = b'R';
    comp[b'W' as usize] = b'W'; comp[b'w' as usize] = b'W';
    comp[b'S' as usize] = b'S'; comp[b's' as usize] = b'S';
    comp[b'V' as usize] = b'B'; comp[b'v' as usize] = b'B';
    comp[b'B' as usize] = b'V'; comp[b'b' as usize] = b'V';
    comp[b'H' as usize] = b'D'; comp[b'h' as usize] = b'D';
    comp[b'D' as usize] = b'H'; comp[b'd' as usize] = b'H';
    comp[b'N' as usize] = b'N'; comp[b'n' as usize] = b'N';

    let mut lo: usize = 0;
    let mut hi: usize = pos - 1;
    while lo < hi {
        let ca = comp[fasta_buf[lo] as usize];
        let cb = comp[fasta_buf[hi] as usize];
        fasta_buf[lo] = cb;
        fasta_buf[hi] = ca;
        lo += 1;
        hi -= 1;
    }
    if lo == hi {
        fasta_buf[lo] = comp[fasta_buf[lo] as usize];
    }

    let mut h: u64 = 0xCBF29CE484222325u64;
    let prime: u64 = 0x100000001B3u64;
    for i in 0..pos {
        h = (h ^ (fasta_buf[i] as u64)).wrapping_mul(prime);
    }
    h
}

fn main() {
    let mut fasta_buf = vec![0u8; 2500000];
    let t0 = nlb_mono_ns();
    let chk = clbg_fasta_run(&mut fasta_buf);
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
