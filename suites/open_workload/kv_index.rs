const MAX_CAP: usize = 65536;
const KEY_STRIDE: usize = 16;
const MAX_KEYS: usize = 16384;
const NUM_OPS: i32 = 120000;
const FNV_OFFSET: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

#[inline(always)]
fn lcg_next(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

#[inline(always)]
fn fnv_mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(FNV_PRIME)
}

fn init_keys() -> Vec<u8> {
    let mut pool = vec![0u8; MAX_KEYS * KEY_STRIDE];
    let mut rng: u32 = 0xCAFEBABE;
    for k in 0..MAX_KEYS {
        let base = k * KEY_STRIDE;
        pool[base] = b'k';
        pool[base + 1] = b'e';
        pool[base + 2] = b'y';
        pool[base + 3] = b'_';
        let mut v = k as u32;
        for d in 0..6 {
            let q = v / 10;
            pool[base + 9 - d] = b'0' + (v - q * 10) as u8;
            v = q;
        }
        let r = lcg_next(&mut rng);
        for j in 10..KEY_STRIDE {
            pool[base + j] = b'a' + ((r >> ((j - 10) * 4)) & 15) as u8;
        }
    }
    pool
}

#[inline(always)]
fn hash_key(pool: &[u8], kid: usize) -> u64 {
    let base = kid * KEY_STRIDE;
    let mut h = FNV_OFFSET;
    for j in 0..KEY_STRIDE {
        h = (h ^ pool[base + j] as u64).wrapping_mul(FNV_PRIME);
    }
    h
}

#[inline(always)]
fn keys_eq(pool: &[u8], a: usize, b: usize) -> bool {
    let ba = a * KEY_STRIDE;
    let bb = b * KEY_STRIDE;
    pool[ba..ba + KEY_STRIDE] == pool[bb..bb + KEY_STRIDE]
}

struct OpenMap {
    state: Vec<u8>,
    hash: Vec<u64>,
    key_id: Vec<i32>,
    val: Vec<i64>,
    cap: usize,
    used: usize,
    tombs: usize,
}

impl OpenMap {
    fn new(cap: usize) -> Self {
        Self {
            state: vec![0u8; MAX_CAP],
            hash: vec![0u64; MAX_CAP],
            key_id: vec![0i32; MAX_CAP],
            val: vec![0i64; MAX_CAP],
            cap,
            used: 0,
            tombs: 0,
        }
    }

    fn rehash(&mut self, requested: usize) {
        let new_cap = requested.min(MAX_CAP);
        let mut new_state = vec![0u8; new_cap];
        let mut new_hash = vec![0u64; new_cap];
        let mut new_key_id = vec![0i32; new_cap];
        let mut new_val = vec![0i64; new_cap];
        let mask = new_cap - 1;
        let mut moved = 0usize;
        for i in 0..self.cap {
            if self.state[i] == 1 {
                let mut slot = (self.hash[i] as usize) & mask;
                while new_state[slot] == 1 {
                    slot = (slot + 1) & mask;
                }
                new_state[slot] = 1;
                new_hash[slot] = self.hash[i];
                new_key_id[slot] = self.key_id[i];
                new_val[slot] = self.val[i];
                moved += 1;
            }
        }
        self.state[..new_cap].copy_from_slice(&new_state);
        self.hash[..new_cap].copy_from_slice(&new_hash);
        self.key_id[..new_cap].copy_from_slice(&new_key_id);
        self.val[..new_cap].copy_from_slice(&new_val);
        self.cap = new_cap;
        self.used = moved;
        self.tombs = 0;
    }

    fn put(&mut self, pool: &[u8], kid: i32, h: u64, val: i64) {
        if (self.used + self.tombs) * 10 >= self.cap * 7 {
            let next_cap = if self.used * 2 >= self.cap { self.cap * 2 } else { self.cap };
            self.rehash(next_cap.min(MAX_CAP));
        }
        let mask = self.cap - 1;
        let mut slot = (h as usize) & mask;
        let mut first_tomb: Option<usize> = None;
        for _ in 0..self.cap {
            let st = self.state[slot];
            if st == 0 {
                let dst = match first_tomb {
                    Some(t) => {
                        self.tombs -= 1;
                        t
                    }
                    None => slot,
                };
                self.state[dst] = 1;
                self.hash[dst] = h;
                self.key_id[dst] = kid;
                self.val[dst] = val;
                self.used += 1;
                return;
            } else if st == 2 {
                if first_tomb.is_none() {
                    first_tomb = Some(slot);
                }
            } else if self.hash[slot] == h && keys_eq(pool, self.key_id[slot] as usize, kid as usize) {
                self.val[slot] = val;
                return;
            }
            slot = (slot + 1) & mask;
        }
    }

    fn get(&self, pool: &[u8], kid: i32, h: u64) -> Option<i64> {
        let mask = self.cap - 1;
        let mut slot = (h as usize) & mask;
        for _ in 0..self.cap {
            let st = self.state[slot];
            if st == 0 {
                return None;
            }
            if st == 1 && self.hash[slot] == h && keys_eq(pool, self.key_id[slot] as usize, kid as usize) {
                return Some(self.val[slot]);
            }
            slot = (slot + 1) & mask;
        }
        None
    }

    fn del(&mut self, pool: &[u8], kid: i32, h: u64) -> bool {
        let mask = self.cap - 1;
        let mut slot = (h as usize) & mask;
        for _ in 0..self.cap {
            let st = self.state[slot];
            if st == 0 {
                return false;
            }
            if st == 1 && self.hash[slot] == h && keys_eq(pool, self.key_id[slot] as usize, kid as usize) {
                self.state[slot] = 2;
                self.used -= 1;
                self.tombs += 1;
                return true;
            }
            slot = (slot + 1) & mask;
        }
        false
    }
}

fn main() {
    let pool = init_keys();
    let mut map = OpenMap::new(1024);
    let mut rng: u32 = 0x2468ACE1;
    let mut hits: u64 = 0;
    let mut misses: u64 = 0;
    let mut dels: u64 = 0;
    let mut chk: u64 = FNV_OFFSET;

    for op in 0..NUM_OPS {
        let r1 = lcg_next(&mut rng) >> 16;
        let r2 = lcg_next(&mut rng) >> 16;
        let kid = (r1 & (MAX_KEYS as u32 - 1)) as i32;
        let h = hash_key(&pool, kid as usize);
        let kind = r2 % 10;
        if kind < 4 {
            map.put(&pool, kid, h, (op * 7 + kid) as i64);
        } else if kind < 8 {
            if let Some(v) = map.get(&pool, kid, h) {
                hits += 1;
                chk = fnv_mix(chk, v as u64);
            } else {
                misses += 1;
                chk = fnv_mix(chk, (kid + 1) as u64);
            }
        } else if map.del(&pool, kid, h) {
            dels += 1;
        }
    }

    let mut live_sum: u64 = 0;
    for i in 0..map.cap {
        if map.state[i] == 1 {
            live_sum = live_sum.wrapping_add(map.val[i] as u64);
        }
    }
    chk = fnv_mix(chk, map.used as u64);
    chk = fnv_mix(chk, hits);
    chk = fnv_mix(chk, misses);
    chk = fnv_mix(chk, dels);
    chk = fnv_mix(chk, live_sum);
    println!("CHECKSUM={:016x}", chk);
}
