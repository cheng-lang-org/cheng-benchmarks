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
fn mbh_mono_ns() -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        clock_gettime(6, &mut ts);
    }
    (ts.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(ts.tv_nsec as u64)
}

struct HttpReq {
    method_code: i32,
    path_off: i32,
    path_len: i32,
    header_count: i32,
    content_length: i32,
    host_hash: u64,
    auth_hash: u64,
    header_hash: u64,
    body_off: i32,
    body_len: i32,
    keep_alive: bool,
    valid: bool,
}

impl HttpReq {
    fn new() -> Self {
        Self {
            method_code: 0,
            path_off: 0,
            path_len: 0,
            header_count: 0,
            content_length: 0,
            host_hash: 0,
            auth_hash: 0,
            header_hash: 0,
            body_off: 0,
            body_len: 0,
            keep_alive: false,
            valid: false,
        }
    }
}

struct Sha256Ctx {
    state: [u32; 8],
    blk: [u8; 64],
    blk_len: i32,
    total_len: u64,
    k: [u32; 64],
}

impl Sha256Ctx {
    fn new() -> Self {
        Self {
            state: [0; 8],
            blk: [0; 64],
            blk_len: 0,
            total_len: 0,
            k: [
                0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
                0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
                0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
                0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
                0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
                0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
                0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
                0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
            ],
        }
    }
}

#[inline(always)]
fn mbh_emit_b(buf: &mut [u8; 2048], pos: &mut i32, b: i32) {
    if *pos < 2048 {
        buf[*pos as usize] = (b & 255) as u8;
        *pos += 1;
    }
}

#[inline(always)]
fn mbh_emit_4(buf: &mut [u8; 2048], pos: &mut i32, a: i32, b: i32, c: i32, d: i32) {
    mbh_emit_b(buf, pos, a);
    mbh_emit_b(buf, pos, b);
    mbh_emit_b(buf, pos, c);
    mbh_emit_b(buf, pos, d);
}

fn mbh_emit_dec(buf: &mut [u8; 2048], pos: &mut i32, v: i32) {
    let mut digits = [0u8; 16];
    let mut n: usize = 0;
    let mut cur = v;
    if cur == 0 {
        mbh_emit_b(buf, pos, 48);
        return;
    }
    while cur > 0 && n < 16 {
        let q = cur / 10;
        let r = cur - q * 10;
        digits[n] = (48 + r) as u8;
        n += 1;
        cur = q;
    }
    let mut i = n as i32 - 1;
    while i >= 0 {
        mbh_emit_b(buf, pos, digits[i as usize] as i32);
        i -= 1;
    }
}

fn mbh_build_request(buf: &mut [u8; 2048], seed: u32) -> i32 {
    let mut p: i32 = 0;
    let mut s = seed;
    let m = (s & 3) as i32;
    if m == 0 { mbh_emit_4(buf, &mut p, 71, 69, 84, 32); }
    else if m == 1 { mbh_emit_4(buf, &mut p, 80, 79, 83, 84); mbh_emit_b(buf, &mut p, 32); }
    else if m == 2 { mbh_emit_4(buf, &mut p, 80, 85, 84, 32); }
    else { mbh_emit_4(buf, &mut p, 68, 69, 76, 69); mbh_emit_b(buf, &mut p, 84); mbh_emit_b(buf, &mut p, 69); mbh_emit_b(buf, &mut p, 32); }
    mbh_emit_4(buf, &mut p, 47, 97, 112, 105);
    mbh_emit_4(buf, &mut p, 47, 118, 50, 47);
    mbh_emit_4(buf, &mut p, 105, 116, 101, 109);
    mbh_emit_b(buf, &mut p, 47);
    s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    mbh_emit_dec(buf, &mut p, ((s >> 16) & 4095) as i32);
    mbh_emit_4(buf, &mut p, 63, 114, 61, 48 + (s & 7) as i32);
    mbh_emit_4(buf, &mut p, 32, 72, 84, 84);
    mbh_emit_4(buf, &mut p, 80, 47, 49, 46);
    mbh_emit_b(buf, &mut p, 49);
    mbh_emit_b(buf, &mut p, 13);
    mbh_emit_b(buf, &mut p, 10);
    mbh_emit_4(buf, &mut p, 72, 111, 115, 116);
    mbh_emit_4(buf, &mut p, 58, 32, 101, 100);
    mbh_emit_4(buf, &mut p, 103, 101, 45, 48 + ((s >> 8) & 7) as i32);
    mbh_emit_4(buf, &mut p, 46, 110, 101, 116);
    mbh_emit_b(buf, &mut p, 13);
    mbh_emit_b(buf, &mut p, 10);
    mbh_emit_4(buf, &mut p, 65, 117, 116, 104);
    mbh_emit_4(buf, &mut p, 111, 114, 105, 122);
    mbh_emit_4(buf, &mut p, 97, 116, 105, 111);
    mbh_emit_4(buf, &mut p, 110, 58, 32, 66);
    mbh_emit_4(buf, &mut p, 101, 97, 114, 101);
    mbh_emit_4(buf, &mut p, 114, 32, 116, 111);
    mbh_emit_b(buf, &mut p, 107);
    mbh_emit_b(buf, &mut p, 95);
    mbh_emit_dec(buf, &mut p, (s & 65535) as i32);
    mbh_emit_b(buf, &mut p, 13);
    mbh_emit_b(buf, &mut p, 10);
    mbh_emit_4(buf, &mut p, 67, 111, 110, 110);
    mbh_emit_4(buf, &mut p, 101, 99, 116, 105);
    mbh_emit_4(buf, &mut p, 111, 110, 58, 32);
    if (s & 16) == 0 {
        mbh_emit_4(buf, &mut p, 107, 101, 101, 112);
        mbh_emit_4(buf, &mut p, 45, 97, 108, 105);
        mbh_emit_b(buf, &mut p, 118);
        mbh_emit_b(buf, &mut p, 101);
    } else {
        mbh_emit_4(buf, &mut p, 99, 108, 111, 115);
        mbh_emit_b(buf, &mut p, 101);
    }
    mbh_emit_b(buf, &mut p, 13);
    mbh_emit_b(buf, &mut p, 10);
    s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    let body_len = 256 + ((s >> 20) & 511) as i32;
    mbh_emit_4(buf, &mut p, 67, 111, 110, 116);
    mbh_emit_4(buf, &mut p, 101, 110, 116, 45);
    mbh_emit_4(buf, &mut p, 76, 101, 110, 103);
    mbh_emit_4(buf, &mut p, 116, 104, 58, 32);
    mbh_emit_dec(buf, &mut p, body_len);
    mbh_emit_b(buf, &mut p, 13);
    mbh_emit_b(buf, &mut p, 10);
    mbh_emit_b(buf, &mut p, 13);
    mbh_emit_b(buf, &mut p, 10);
    for _ in 0..body_len {
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        mbh_emit_b(buf, &mut p, ((s >> 24) & 255) as i32);
    }
    p
}

#[inline(always)]
fn mbh_to_lower(c: i32) -> i32 {
    if c >= 65 && c <= 90 { c + 32 } else { c }
}

fn mbh_hash_range_ci(buf: &[u8; 2048], off: i32, n: i32) -> u64 {
    let mut h: u64 = 2166136261u64;
    for i in 0..n {
        h = (h ^ mbh_to_lower(buf[(off + i) as usize] as i32) as u64).wrapping_mul(16777619u64);
    }
    h
}

fn mbh_hash_range(buf: &[u8; 2048], off: i32, n: i32) -> u64 {
    let mut h: u64 = 2166136261u64;
    for i in 0..n {
        h = (h ^ (buf[(off + i) as usize] as u64)).wrapping_mul(16777619u64);
    }
    h
}

fn mbh_parse_http(buf: &[u8; 2048], n: i32, req: &mut HttpReq) {
    req.method_code = 0;
    req.path_off = 0;
    req.path_len = 0;
    req.header_count = 0;
    req.content_length = 0;
    req.host_hash = 0;
    req.auth_hash = 0;
    req.header_hash = 14695981039346656037u64;
    req.body_off = 0;
    req.body_len = 0;
    req.keep_alive = false;
    req.valid = false;
    let mut pos: i32 = 0;
    let m_start = pos;
    while pos < n && buf[pos as usize] != 32 { pos += 1; }
    let m_len = pos - m_start;
    if m_len == 3 && buf[m_start as usize] == 71 { req.method_code = 1; }
    else if m_len == 4 && buf[m_start as usize] == 80 { req.method_code = 2; }
    else if m_len == 3 && buf[m_start as usize] == 80 { req.method_code = 3; }
    else if m_len == 6 && buf[m_start as usize] == 68 { req.method_code = 4; }
    if pos >= n { return; }
    pos += 1;
    req.path_off = pos;
    while pos < n && buf[pos as usize] != 32 { pos += 1; }
    req.path_len = pos - req.path_off;
    while pos < n && buf[pos as usize] != 10 { pos += 1; }
    if pos < n { pos += 1; }
    while pos < n {
        if pos + 1 < n && buf[pos as usize] == 13 && buf[(pos + 1) as usize] == 10 {
            pos += 2;
            break;
        }
        let k_off = pos;
        while pos < n && buf[pos as usize] != 58 && buf[pos as usize] != 13 { pos += 1; }
        let k_len = pos - k_off;
        if pos < n && buf[pos as usize] == 58 { pos += 1; }
        while pos < n && (buf[pos as usize] == 32 || buf[pos as usize] == 9) { pos += 1; }
        let v_off = pos;
        while pos < n && buf[pos as usize] != 13 && buf[pos as usize] != 10 { pos += 1; }
        let v_len = pos - v_off;
        if pos + 1 < n && buf[pos as usize] == 13 && buf[(pos + 1) as usize] == 10 { pos += 2; }
        else if pos < n && buf[pos as usize] == 10 { pos += 1; }
        let kh = mbh_hash_range_ci(buf, k_off, k_len);
        let vh = mbh_hash_range(buf, v_off, v_len);
        req.header_count += 1;
        req.header_hash = (req.header_hash ^ kh ^ vh).wrapping_mul(1099511628211u64);
        if k_len == 4 && mbh_to_lower(buf[k_off as usize] as i32) == 104 { req.host_hash = vh; }
        else if k_len == 13 && mbh_to_lower(buf[k_off as usize] as i32) == 97 { req.auth_hash = vh; }
        else if k_len == 10 && mbh_to_lower(buf[k_off as usize] as i32) == 99 {
            if v_len >= 4 && mbh_to_lower(buf[v_off as usize] as i32) == 107 { req.keep_alive = true; }
        } else if k_len == 14 && mbh_to_lower(buf[k_off as usize] as i32) == 99 {
            let mut cl: i32 = 0;
            for j in 0..v_len {
                let d = buf[(v_off + j) as usize] as i32;
                if d >= 48 && d <= 57 { cl = cl * 10 + (d - 48); }
            }
            req.content_length = cl;
        }
    }
    req.body_off = pos;
    if pos + req.content_length <= n {
        req.body_len = req.content_length;
        req.valid = true;
    }
}

#[inline(always)]
fn mbh_rotr32(x: u32, n: u32) -> u32 {
    (x >> n) | (x << (32 - n))
}

fn mbh_sha256_reset(ctx: &mut Sha256Ctx) {
    ctx.state[0] = 0x6a09e667;
    ctx.state[1] = 0xbb67ae85;
    ctx.state[2] = 0x3c6ef372;
    ctx.state[3] = 0xa54ff53a;
    ctx.state[4] = 0x510e527f;
    ctx.state[5] = 0x9b05688c;
    ctx.state[6] = 0x1f83d9ab;
    ctx.state[7] = 0x5be0cd19;
    ctx.blk_len = 0;
    ctx.total_len = 0;
}

fn mbh_sha256_compress(ctx: &mut Sha256Ctx) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        let j = i * 4;
        w[i] = ((ctx.blk[j] as u32) << 24) | ((ctx.blk[j + 1] as u32) << 16) |
               ((ctx.blk[j + 2] as u32) << 8) | (ctx.blk[j + 3] as u32);
    }
    for i in 16..64 {
        let s0 = mbh_rotr32(w[i - 15], 7) ^ mbh_rotr32(w[i - 15], 18) ^ (w[i - 15] >> 3);
        let s1 = mbh_rotr32(w[i - 2], 17) ^ mbh_rotr32(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let mut a = ctx.state[0];
    let mut b = ctx.state[1];
    let mut c = ctx.state[2];
    let mut d = ctx.state[3];
    let mut e = ctx.state[4];
    let mut f = ctx.state[5];
    let mut g = ctx.state[6];
    let mut h = ctx.state[7];
    for i in 0..64 {
        let s1 = mbh_rotr32(e, 6) ^ mbh_rotr32(e, 11) ^ mbh_rotr32(e, 25);
        let ch = (e & f) ^ ((!e) & g);
        let temp1 = h.wrapping_add(s1).wrapping_add(ch).wrapping_add(ctx.k[i]).wrapping_add(w[i]);
        let s0 = mbh_rotr32(a, 2) ^ mbh_rotr32(a, 13) ^ mbh_rotr32(a, 22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let temp2 = s0.wrapping_add(maj);
        h = g; g = f; f = e; e = d.wrapping_add(temp1);
        d = c; c = b; b = a; a = temp1.wrapping_add(temp2);
    }
    ctx.state[0] = ctx.state[0].wrapping_add(a);
    ctx.state[1] = ctx.state[1].wrapping_add(b);
    ctx.state[2] = ctx.state[2].wrapping_add(c);
    ctx.state[3] = ctx.state[3].wrapping_add(d);
    ctx.state[4] = ctx.state[4].wrapping_add(e);
    ctx.state[5] = ctx.state[5].wrapping_add(f);
    ctx.state[6] = ctx.state[6].wrapping_add(g);
    ctx.state[7] = ctx.state[7].wrapping_add(h);
}

#[inline(always)]
fn mbh_sha256_update_byte(ctx: &mut Sha256Ctx, b: u8) {
    ctx.blk[ctx.blk_len as usize] = b;
    ctx.blk_len += 1;
    ctx.total_len += 1;
    if ctx.blk_len == 64 {
        mbh_sha256_compress(ctx);
        ctx.blk_len = 0;
    }
}

fn mbh_sha256_update_range(ctx: &mut Sha256Ctx, buf: &[u8; 2048], off: i32, n: i32) {
    for i in 0..n { mbh_sha256_update_byte(ctx, buf[(off + i) as usize]); }
}

fn mbh_sha256_final(ctx: &mut Sha256Ctx) -> u64 {
    let total_bits = ctx.total_len * 8;
    mbh_sha256_update_byte(ctx, 0x80);
    while ctx.blk_len != 56 { mbh_sha256_update_byte(ctx, 0); }
    for i in 0..8 {
        let shift = ((7 - i) * 8) as u32;
        ctx.blk[56 + i] = ((total_bits >> shift) & 255) as u8;
    }
    mbh_sha256_compress(ctx);
    let lo = ((ctx.state[0] as u64) << 32) | (ctx.state[1] as u64);
    let hi = ((ctx.state[6] as u64) << 32) | (ctx.state[7] as u64);
    lo ^ hi.wrapping_mul(1099511628211u64)
}

fn main() {
    let mut buf = [0u8; 2048];
    let mut req = HttpReq::new();
    let mut ctx = Sha256Ctx::new();
    let iters = 2000;
    let mut chk: u64 = 0;
    let t0 = mbh_mono_ns();
    for it in 0..iters {
        let seed = 0x2468ACE1u32.wrapping_add((it as u32).wrapping_mul(65537));
        let n = mbh_build_request(&mut buf, seed);
        mbh_parse_http(&buf, n, &mut req);
        mbh_sha256_reset(&mut ctx);
        mbh_sha256_update_byte(&mut ctx, req.method_code as u8);
        mbh_sha256_update_range(&mut ctx, &buf, req.path_off, req.path_len);
        mbh_sha256_update_range(&mut ctx, &buf, req.body_off, req.body_len);
        let dig = mbh_sha256_final(&mut ctx);
        let ka: u64 = if req.keep_alive { 1 } else { 0 };
        chk ^= dig ^ req.host_hash ^ req.auth_hash ^ req.header_hash ^ (ka << 3) ^ (req.header_count as u64);
    }
    let dt = mbh_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
