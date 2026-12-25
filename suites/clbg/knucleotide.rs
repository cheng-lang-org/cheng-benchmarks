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

#[inline]
fn clbg_kn_hash(key: u64, mask: u64) -> usize {
    let mut h = key.wrapping_mul(0x9E3779B97F4A7C15u64);
    h ^= h >> 30;
    (h & mask) as usize
}

#[inline(never)]
fn clbg_kn_count(kn_seq: &[u8], kn_keys: &mut [u64], kn_vals: &mut [u32], seq_len: usize, kmer_len: usize, cap: usize) {
    let empty_key: u64 = 0xFFFFFFFFFFFFFFFFu64;
    for ci in 0..cap {
        kn_keys[ci] = empty_key;
        kn_vals[ci] = 0;
    }
    let cap_mask = (cap - 1) as u64;
    let key_mask = (1u64 << (kmer_len * 2)) - 1u64;
    let mut key: u64 = 0;
    let mut i: usize = 0;
    while i < kmer_len - 1 {
        key = ((key << 2) | (kn_seq[i] as u64)) & key_mask;
        i += 1;
    }
    while i < seq_len {
        key = ((key << 2) | (kn_seq[i] as u64)) & key_mask;
        let mut idx = clbg_kn_hash(key, cap_mask);
        loop {
            let cur = kn_keys[idx];
            if cur == key {
                kn_vals[idx] += 1;
                break;
            }
            if cur == empty_key {
                kn_keys[idx] = key;
                kn_vals[idx] = 1;
                break;
            }
            idx = (idx + 1) & (cap - 1);
        }
        i += 1;
    }
}

#[inline(never)]
fn clbg_kn_lookup(kn_keys: &[u64], kn_vals: &[u32], key: u64, cap: usize) -> u32 {
    let empty_key: u64 = 0xFFFFFFFFFFFFFFFFu64;
    let cap_mask = (cap - 1) as u64;
    let mut idx = clbg_kn_hash(key, cap_mask);
    loop {
        let cur = kn_keys[idx];
        if cur == key {
            return kn_vals[idx];
        }
        if cur == empty_key {
            return 0;
        }
        idx = (idx + 1) & (cap - 1);
    }
}

#[inline]
fn clbg_kn_mix(h: u64, x: u64) -> u64 {
    let mut z = h ^ x.wrapping_add(0x9E3779B97F4A7C15u64);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9u64);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EBu64);
    z ^ (z >> 31)
}

#[inline(never)]
fn clbg_knucleotide_run(kn_seq: &mut [u8], kn_keys: &mut [u64], kn_vals: &mut [u32]) -> u64 {
    let seq_len: usize = 500000;
    let im: i32 = 139968;
    let ia: i32 = 3877;
    let ic: i32 = 29573;
    let inv_im: f64 = 1.0 / 139968.0;
    let mut seed: i32 = 42;
    for i in 0..seq_len {
        seed = (seed * ia + ic) % im;
        let r = (seed as f64) * inv_im;
        let b: u8 = if r < 0.3029549426680 {
            0
        } else if r < 0.5009432431601 {
            1
        } else if r < 0.6984905497992 {
            2
        } else {
            3
        };
        kn_seq[i] = b;
    }

    let mut chk: u64 = 0xCBF29CE484222325u64;
    clbg_kn_count(kn_seq, kn_keys, kn_vals, seq_len, 1, 16384);
    chk = clbg_kn_mix(chk, clbg_kn_lookup(kn_keys, kn_vals, 0u64, 16384) as u64);
    clbg_kn_count(kn_seq, kn_keys, kn_vals, seq_len, 2, 16384);
    chk = clbg_kn_mix(chk, clbg_kn_lookup(kn_keys, kn_vals, 12u64, 16384) as u64);
    clbg_kn_count(kn_seq, kn_keys, kn_vals, seq_len, 3, 16384);
    chk = clbg_kn_mix(chk, clbg_kn_lookup(kn_keys, kn_vals, 43u64, 16384) as u64);
    clbg_kn_count(kn_seq, kn_keys, kn_vals, seq_len, 4, 16384);
    chk = clbg_kn_mix(chk, clbg_kn_lookup(kn_keys, kn_vals, 172u64, 16384) as u64);
    clbg_kn_count(kn_seq, kn_keys, kn_vals, seq_len, 6, 16384);
    chk = clbg_kn_mix(chk, clbg_kn_lookup(kn_keys, kn_vals, 2767u64, 16384) as u64);
    clbg_kn_count(kn_seq, kn_keys, kn_vals, seq_len, 12, 1048576);
    chk = clbg_kn_mix(chk, clbg_kn_lookup(kn_keys, kn_vals, 11337487u64, 1048576) as u64);
    chk
}

fn main() {
    let mut kn_seq = vec![0u8; 500000];
    let mut kn_keys = vec![0u64; 1048576];
    let mut kn_vals = vec![0u32; 1048576];
    let t0 = nlb_mono_ns();
    let chk = clbg_knucleotide_run(&mut kn_seq, &mut kn_keys, &mut kn_vals);
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
