const SRC_LEN: usize = 32768;
const DICT_SIZE: usize = 4096;
const HASH_SIZE: usize = 8192;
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

fn build_input() -> Vec<u8> {
    let phrases: [&[u8]; 8] = [
        b"fn compute_hash(key: uint64): uint64 = return (key * 1099511628211) ^ 0x55;\n",
        b"if node.dirty && node.children > 0: relayout_subtree(node, width, height)\n",
        b"{\"service\":\"edge-router\",\"status\":\"healthy\",\"latency_ms\":12,\"ok\":true}\n",
        b"for i in 0..<n: acc = acc + weights[i] * values[i];\n",
        b"let entry = table.lookup(token); if entry >= 0: return entry;\n",
        b"while head < tail: let u = queue[head]; head = head + 1;\n",
        b"type Box = object\n    x: int32\n    y: int32\n    w: int32\n    h: int32\n",
        b"return CHECKSUM_OK_2026_OPEN_WORKLOAD_BENCHMARK_SUITE;\n",
    ];
    let mut src = Vec::with_capacity(SRC_LEN);
    let mut rng: u32 = 0x51A7F00D;
    let mut idx = 0usize;
    while src.len() < SRC_LEN {
        let r = lcg_next(&mut rng) >> 16;
        let p = phrases[(r & 7) as usize];
        for &b in p {
            if src.len() >= SRC_LEN {
                break;
            }
            src.push(b);
        }
        if (r & 15) == 0 && src.len() + 8 < SRC_LEN {
            src.push(b'0' + (idx % 10) as u8);
            src.push(b'a' + ((r >> 4) % 26) as u8);
            src.push(b'\n');
        }
        idx += 1;
    }
    src
}

struct HashDict {
    key: Vec<i32>,
    code: Vec<i16>,
}

impl HashDict {
    fn new() -> Self {
        Self {
            key: vec![0i32; HASH_SIZE],
            code: vec![-1i16; HASH_SIZE],
        }
    }
    fn clear(&mut self) {
        self.code.fill(-1);
    }
    fn find(&self, prefix: i32, ch: u8) -> i32 {
        let key = (prefix << 8) | ch as i32;
        let mut slot = (((key as u32).wrapping_mul(2654435761)) >> 19) as usize & (HASH_SIZE - 1);
        while self.code[slot] >= 0 {
            if self.key[slot] == key {
                return self.code[slot] as i32;
            }
            slot = (slot + 1) & (HASH_SIZE - 1);
        }
        -1
    }
    fn insert(&mut self, prefix: i32, ch: u8, code: i32) {
        let key = (prefix << 8) | ch as i32;
        let mut slot = (((key as u32).wrapping_mul(2654435761)) >> 19) as usize & (HASH_SIZE - 1);
        while self.code[slot] >= 0 {
            slot = (slot + 1) & (HASH_SIZE - 1);
        }
        self.key[slot] = key;
        self.code[slot] = code as i16;
    }
}

fn lzw_compress(src: &[u8], ht: &mut HashDict, out: &mut Vec<u16>) {
    ht.clear();
    out.clear();
    let mut next_code: i32 = 257;
    let mut w = src[0] as i32;
    for &c in &src[1..] {
        let found = ht.find(w, c);
        if found >= 0 {
            w = found;
        } else {
            out.push(w as u16);
            if next_code < DICT_SIZE as i32 {
                ht.insert(w, c, next_code);
                next_code += 1;
            } else {
                out.push(256);
                ht.clear();
                next_code = 257;
            }
            w = c as i32;
        }
    }
    out.push(w as u16);
}

fn lzw_decompress(
    codes: &[u16],
    dict_prefix: &mut [i32; DICT_SIZE],
    dict_byte: &mut [u8; DICT_SIZE],
    stack: &mut [u8; DICT_SIZE],
    dst: &mut Vec<u8>,
) {
    dst.clear();
    let mut next_code: i32 = 257;
    let mut prev: i32 = -1;
    let mut first_char: u8 = 0;
    for &raw_k in codes {
        let k = raw_k as i32;
        if k == 256 {
            next_code = 257;
            prev = -1;
            continue;
        }
        if prev < 0 {
            first_char = k as u8;
            dst.push(first_char);
            prev = k;
            continue;
        }
        let mut sp = 0usize;
        let mut cur = k;
        if cur >= next_code {
            stack[sp] = first_char;
            sp += 1;
            cur = prev;
        }
        while cur >= 257 && sp < DICT_SIZE {
            stack[sp] = dict_byte[cur as usize];
            sp += 1;
            cur = dict_prefix[cur as usize];
        }
        first_char = cur as u8;
        dst.push(first_char);
        while sp > 0 {
            sp -= 1;
            dst.push(stack[sp]);
        }
        if next_code < DICT_SIZE as i32 {
            dict_prefix[next_code as usize] = prev;
            dict_byte[next_code as usize] = first_char;
            next_code += 1;
        }
        prev = k;
    }
}

fn main() {
    let mut src = build_input();
    let mut ht = HashDict::new();
    let mut codes = Vec::with_capacity(SRC_LEN);
    let mut dst = Vec::with_capacity(SRC_LEN);
    let mut dict_prefix = [0i32; DICT_SIZE];
    let mut dict_byte = [0u8; DICT_SIZE];
    let mut stack = [0u8; DICT_SIZE];

    let mut chk = FNV_OFFSET;
    let iters = 40usize;
    for it in 0..iters {
        src[(it * 71) & (SRC_LEN - 1)] = b'A' + (it % 26) as u8;
        lzw_compress(&src, &mut ht, &mut codes);
        lzw_decompress(&codes, &mut dict_prefix, &mut dict_byte, &mut stack, &mut dst);
        if dst.len() != src.len() {
            eprintln!("LEN_MISMATCH iter={} got={} want={}", it, dst.len(), src.len());
            std::process::exit(1);
        }
        let mut dh = FNV_OFFSET;
        for i in 0..SRC_LEN {
            if dst[i] != src[i] {
                eprintln!("BYTE_MISMATCH iter={} pos={}", it, i);
                std::process::exit(1);
            }
            dh = (dh ^ dst[i] as u64).wrapping_mul(FNV_PRIME);
        }
        chk = fnv_mix(chk, codes.len() as u64);
        chk = fnv_mix(chk, dh);
    }
    println!("CHECKSUM={:016x}", chk);
}
