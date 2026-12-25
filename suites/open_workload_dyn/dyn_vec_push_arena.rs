#[inline(always)]
fn lcg_next(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

#[inline(always)]
fn fnv_mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(1099511628211)
}

fn shell_sort_pass(vals: &mut [i64], tags: &mut [u8], n: usize, gap: usize) {
    let mut i = gap;
    while i < n {
        let key_v = vals[i];
        let key_t = tags[i];
        let mut j = i;
        while j >= gap && vals[j - gap] > key_v {
            vals[j] = vals[j - gap];
            tags[j] = tags[j - gap];
            j -= gap;
        }
        vals[j] = key_v;
        tags[j] = key_t;
        i += 1;
    }
}

fn run_arena_round(round_idx: i32, seed: &mut u32) -> u64 {
    let n = (256 + (lcg_next(seed) & 1023)) as usize;
    let mut vals: Vec<i64> = Vec::new();
    let mut tags: Vec<u8> = Vec::new();
    for i in 0..n {
        let r = lcg_next(seed);
        let v = (r ^ ((round_idx * 131 + (i as i32) * 17) as u32)) as i64;
        vals.push(v);
        tags.push(((r >> 24) & 255) as u8);
    }
    for i in 0..n {
        let prev = if i > 0 { vals[i - 1] } else { 0 };
        vals[i] = (vals[i] ^ (prev >> 3)) + (tags[i] as i64);
    }
    let gaps: [usize; 8] = [701, 301, 132, 57, 23, 10, 4, 1];
    for &g in &gaps {
        if g < n {
            shell_sort_pass(&mut vals, &mut tags, n, g);
        }
    }
    let mut h: u64 = 14695981039346656037;
    h = fnv_mix(h, vals.len() as u64);
    for i in 0..n {
        h = fnv_mix(h, vals[i] as u64);
        h = fnv_mix(h, tags[i] as u64);
    }
    h
}

fn main() {
    let mut seed: u32 = 0x13579BDF;
    let mut chk: u64 = 14695981039346656037;
    for r in 0..4000 {
        let rh = run_arena_round(r, &mut seed);
        chk = fnv_mix(chk, rh);
    }
    println!("CHECKSUM={:016x}", chk);
}
