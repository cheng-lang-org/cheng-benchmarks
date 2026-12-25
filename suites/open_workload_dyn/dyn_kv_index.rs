#[inline(always)]
fn lcg_next(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

#[inline(always)]
fn fnv_mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(1099511628211)
}

fn init_keys(pool: &mut Vec<u8>, count: i32) {
    pool.reserve((count as usize) * 16);
    let mut rng: u32 = 0xCAFEBABE;
    for k in 0..count {
        pool.push(b'k');
        pool.push(b'e');
        pool.push(b'y');
        pool.push(b'_');
        let mut digits = [0u8; 6];
        let mut v = k as u32;
        for d in 0..6 {
            let q = v / 10;
            digits[5 - d] = (48 + (v - q * 10)) as u8;
            v = q;
        }
        for d in 0..6 {
            pool.push(digits[d]);
        }
        let r = lcg_next(&mut rng);
        for j in 0..6 {
            pool.push((97 + ((r >> (j * 4)) & 15)) as u8);
        }
    }
}

fn hash_key(pool: &[u8], kid: i32) -> u64 {
    let base = (kid as usize) * 16;
    let mut h: u64 = 14695981039346656037;
    for j in 0..16 {
        h = (h ^ (pool[base + j] as u64)).wrapping_mul(1099511628211);
    }
    h
}

fn keys_eq(pool: &[u8], a: i32, b: i32) -> bool {
    let ba = (a as usize) * 16;
    let bb = (b as usize) * 16;
    for j in 0..16 {
        if pool[ba + j] != pool[bb + j] {
            return false;
        }
    }
    true
}

struct DynMap {
    state: Vec<u8>,
    hash: Vec<u64>,
    key_id: Vec<i32>,
    val: Vec<i64>,
    cap: i32,
    used: i32,
    tombs: i32,
}

fn rehash(m: &mut DynMap, new_cap: i32) {
    let nc = new_cap as usize;
    let mut n_state = vec![0u8; nc];
    let mut n_hash = vec![0u64; nc];
    let mut n_key_id = vec![0i32; nc];
    let mut n_val = vec![0i64; nc];
    let mask = nc - 1;
    let mut moved = 0i32;
    for i in 0..(m.cap as usize) {
        if m.state[i] == 1 {
            let mut slot = (m.hash[i] as usize) & mask;
            while n_state[slot] == 1 {
                slot = (slot + 1) & mask;
            }
            n_state[slot] = 1;
            n_hash[slot] = m.hash[i];
            n_key_id[slot] = m.key_id[i];
            n_val[slot] = m.val[i];
            moved += 1;
        }
    }
    m.state = n_state;
    m.hash = n_hash;
    m.key_id = n_key_id;
    m.val = n_val;
    m.cap = new_cap;
    m.used = moved;
    m.tombs = 0;
}

fn map_put(m: &mut DynMap, pool: &[u8], kid: i32, h: u64, v: i64) {
    if (m.used + m.tombs) * 10 >= m.cap * 7 {
        let mut next_cap = m.cap;
        if m.used * 2 >= m.cap {
            next_cap = m.cap * 2;
        }
        rehash(m, next_cap);
    }
    let mask = (m.cap as usize) - 1;
    let mut slot = (h as usize) & mask;
    let mut first_tomb = -1i32;
    for _ in 0..m.cap {
        let st = m.state[slot];
        if st == 0 {
            let mut dst = slot;
            if first_tomb >= 0 {
                dst = first_tomb as usize;
                m.tombs -= 1;
            }
            m.state[dst] = 1;
            m.hash[dst] = h;
            m.key_id[dst] = kid;
            m.val[dst] = v;
            m.used += 1;
            return;
        } else if st == 2 {
            if first_tomb < 0 {
                first_tomb = slot as i32;
            }
        } else if m.hash[slot] == h && keys_eq(pool, m.key_id[slot], kid) {
            m.val[slot] = v;
            return;
        }
        slot = (slot + 1) & mask;
    }
}

fn map_get(m: &DynMap, pool: &[u8], kid: i32, h: u64) -> Option<i64> {
    let mask = (m.cap as usize) - 1;
    let mut slot = (h as usize) & mask;
    for _ in 0..m.cap {
        let st = m.state[slot];
        if st == 0 {
            return None;
        }
        if st == 1 && m.hash[slot] == h && keys_eq(pool, m.key_id[slot], kid) {
            return Some(m.val[slot]);
        }
        slot = (slot + 1) & mask;
    }
    None
}

fn map_del(m: &mut DynMap, pool: &[u8], kid: i32, h: u64) -> bool {
    let mask = (m.cap as usize) - 1;
    let mut slot = (h as usize) & mask;
    for _ in 0..m.cap {
        let st = m.state[slot];
        if st == 0 {
            return false;
        }
        if st == 1 && m.hash[slot] == h && keys_eq(pool, m.key_id[slot], kid) {
            m.state[slot] = 2;
            m.used -= 1;
            m.tombs += 1;
            return true;
        }
        slot = (slot + 1) & mask;
    }
    false
}

fn main() {
    let key_count = 32768i32;
    let mut pool: Vec<u8> = Vec::new();
    init_keys(&mut pool, key_count);
    let mut hashes: Vec<u64> = Vec::with_capacity(key_count as usize);
    for k in 0..key_count {
        hashes.push(hash_key(&pool, k));
    }

    let mut m = DynMap {
        state: vec![0u8; 64],
        hash: vec![0u64; 64],
        key_id: vec![0i32; 64],
        val: vec![0i64; 64],
        cap: 64,
        used: 0,
        tombs: 0,
    };

    let mut rng: u32 = 0x13572468;
    let mut chk: u64 = 14695981039346656037;
    for round in 0..4i32 {
        for k in 0..key_count {
            let v = (k as i64) * 17 + (round as i64);
            map_put(&mut m, &pool, k, hashes[k as usize], v);
        }
        for _ in 0..40000 {
            let r = lcg_next(&mut rng);
            let k = ((r >> 4) & 32767) as i32;
            let op = r & 7;
            if op < 5 {
                if let Some(got) = map_get(&m, &pool, k, hashes[k as usize]) {
                    chk = fnv_mix(chk, got as u64);
                } else {
                    chk = fnv_mix(chk, 0xDEAD);
                }
            } else if op < 7 {
                let _ = map_del(&mut m, &pool, k, hashes[k as usize]);
            } else {
                let nv = (r as i64) ^ (k as i64);
                map_put(&mut m, &pool, k, hashes[k as usize], nv);
            }
        }
    }
    chk = fnv_mix(chk, m.cap as u64);
    chk = fnv_mix(chk, m.used as u64);
    chk = fnv_mix(chk, m.tombs as u64);
    for i in 0..(m.cap as usize) {
        if m.state[i] == 1 {
            chk = fnv_mix(chk, m.val[i] as u64);
        }
    }
    println!("CHECKSUM={:016x}", chk);
}
