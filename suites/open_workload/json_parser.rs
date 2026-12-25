const BUF_CAP: usize = 262144;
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

fn append_byte(buf: &mut Vec<u8>, b: u8) {
    if buf.len() < BUF_CAP {
        buf.push(b);
    }
}

fn append_bytes(buf: &mut Vec<u8>, s: &[u8]) {
    for &b in s {
        if buf.len() >= BUF_CAP {
            break;
        }
        buf.push(b);
    }
}

fn append_i32(buf: &mut Vec<u8>, v: i32) {
    let mut digits = [0u8; 16];
    let mut n = 0usize;
    let mut u: u32 = if v < 0 {
        append_byte(buf, b'-');
        (0i32).wrapping_sub(v) as u32
    } else {
        v as u32
    };
    if u == 0 {
        append_byte(buf, b'0');
        return;
    }
    while u > 0 && n < 16 {
        let q = u / 10;
        digits[n] = b'0' + (u - q * 10) as u8;
        n += 1;
        u = q;
    }
    for i in (0..n).rev() {
        append_byte(buf, digits[i]);
    }
}

fn build_json_payload() -> Vec<u8> {
    let mut buf = Vec::with_capacity(BUF_CAP);
    let mut rng: u32 = 0x13579BDF;
    append_byte(&mut buf, b'[');
    let mut count: i32 = 0;
    while buf.len() + 256 < BUF_CAP {
        if count > 0 {
            append_byte(&mut buf, b',');
        }
        let r1 = lcg_next(&mut rng) >> 16;
        let r2 = lcg_next(&mut rng) >> 16;
        let r3 = lcg_next(&mut rng) >> 16;
        append_bytes(&mut buf, b"{\"id\":");
        append_i32(&mut buf, count * 3 + (r1 & 127) as i32);
        append_bytes(&mut buf, b",\"name\":\"item_");
        append_i32(&mut buf, (r2 & 9999) as i32);
        if (r3 & 7) == 0 {
            append_bytes(&mut buf, b"\\\"q\\n");
        }
        append_bytes(&mut buf, b"\",\"ok\":");
        if (r3 & 1) != 0 {
            append_bytes(&mut buf, b"true");
        } else {
            append_bytes(&mut buf, b"false");
        }
        append_bytes(&mut buf, b",\"meta\":{\"k\":");
        append_i32(&mut buf, (r1 & 1023) as i32 - 512);
        append_bytes(&mut buf, b",\"tags\":[\"a\",\"bc\",\"def\"],\"vals\":[");
        let nvals = 3 + (r2 & 3) as i32;
        for j in 0..nvals {
            if j > 0 {
                append_byte(&mut buf, b',');
            }
            let rv = lcg_next(&mut rng) >> 16;
            append_i32(&mut buf, (rv & 2047) as i32 - 1024);
        }
        if (r3 & 3) == 0 {
            append_bytes(&mut buf, b"],\"opt\":null}}");
        } else {
            append_bytes(&mut buf, b"],\"opt\":{\"z\":");
            append_i32(&mut buf, (r3 & 255) as i32);
            append_bytes(&mut buf, b"}}}");
        }
        count += 1;
    }
    append_byte(&mut buf, b']');
    buf
}

struct JsonParser<'a> {
    buf: &'a [u8],
    pos: usize,
    hash: u64,
    num_sum: u64,
    str_len_sum: u64,
    tok_count: u64,
}

impl<'a> JsonParser<'a> {
    #[inline(always)]
    fn skip_ws(&mut self) {
        while self.pos < self.buf.len() {
            let c = self.buf[self.pos];
            if c == b' ' || c == b'\t' || c == b'\n' || c == b'\r' {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn parse_string(&mut self) {
        self.pos += 1;
        let mut sh: u64 = 2166136261;
        let mut sl: u64 = 0;
        while self.pos < self.buf.len() {
            let c = self.buf[self.pos];
            self.pos += 1;
            if c == b'"' {
                break;
            }
            if c == b'\\' && self.pos < self.buf.len() {
                let e = self.buf[self.pos];
                self.pos += 1;
                sh = (sh ^ (e as u64 + 128)).wrapping_mul(16777619);
                sl += 1;
            } else {
                sh = (sh ^ c as u64).wrapping_mul(16777619);
                sl += 1;
            }
        }
        self.hash = fnv_mix(self.hash, sh);
        self.str_len_sum = self.str_len_sum.wrapping_add(sl);
        self.tok_count += 1;
    }

    fn parse_number(&mut self) {
        let mut neg = false;
        if self.pos < self.buf.len() && self.buf[self.pos] == b'-' {
            neg = true;
            self.pos += 1;
        }
        let mut v: i64 = 0;
        while self.pos < self.buf.len() {
            let c = self.buf[self.pos];
            if c >= b'0' && c <= b'9' {
                v = v * 10 + (c - b'0') as i64;
                self.pos += 1;
            } else {
                break;
            }
        }
        if neg {
            v = -v;
        }
        self.num_sum = self.num_sum.wrapping_add(v as u64);
        self.hash = fnv_mix(self.hash, v as u64);
        self.tok_count += 1;
    }

    fn parse_value(&mut self, depth: i32) -> bool {
        if depth > 32 {
            return false;
        }
        self.skip_ws();
        if self.pos >= self.buf.len() {
            return false;
        }
        let c = self.buf[self.pos];
        if c == b'{' {
            self.pos += 1;
            self.tok_count += 1;
            self.hash = fnv_mix(self.hash, 0x7B);
            self.skip_ws();
            if self.pos < self.buf.len() && self.buf[self.pos] == b'}' {
                self.pos += 1;
                return true;
            }
            let mut fields: u64 = 0;
            while self.pos < self.buf.len() {
                self.skip_ws();
                if self.pos < self.buf.len() && self.buf[self.pos] == b'"' {
                    self.parse_string();
                } else {
                    return false;
                }
                self.skip_ws();
                if self.pos < self.buf.len() && self.buf[self.pos] == b':' {
                    self.pos += 1;
                } else {
                    return false;
                }
                if !self.parse_value(depth + 1) {
                    return false;
                }
                fields += 1;
                self.skip_ws();
                if self.pos < self.buf.len() && self.buf[self.pos] == b',' {
                    self.pos += 1;
                } else if self.pos < self.buf.len() && self.buf[self.pos] == b'}' {
                    self.pos += 1;
                    self.hash = fnv_mix(self.hash, fields);
                    return true;
                } else {
                    return false;
                }
            }
            false
        } else if c == b'[' {
            self.pos += 1;
            self.tok_count += 1;
            self.hash = fnv_mix(self.hash, 0x5B);
            self.skip_ws();
            if self.pos < self.buf.len() && self.buf[self.pos] == b']' {
                self.pos += 1;
                return true;
            }
            let mut elems: u64 = 0;
            while self.pos < self.buf.len() {
                if !self.parse_value(depth + 1) {
                    return false;
                }
                elems += 1;
                self.skip_ws();
                if self.pos < self.buf.len() && self.buf[self.pos] == b',' {
                    self.pos += 1;
                } else if self.pos < self.buf.len() && self.buf[self.pos] == b']' {
                    self.pos += 1;
                    self.hash = fnv_mix(self.hash, elems);
                    return true;
                } else {
                    return false;
                }
            }
            false
        } else if c == b'"' {
            self.parse_string();
            true
        } else if c == b'-' || (c >= b'0' && c <= b'9') {
            self.parse_number();
            true
        } else if c == b't' && self.pos + 4 <= self.buf.len() {
            self.pos += 4;
            self.hash = fnv_mix(self.hash, 11);
            self.tok_count += 1;
            true
        } else if c == b'f' && self.pos + 5 <= self.buf.len() {
            self.pos += 5;
            self.hash = fnv_mix(self.hash, 22);
            self.tok_count += 1;
            true
        } else if c == b'n' && self.pos + 4 <= self.buf.len() {
            self.pos += 4;
            self.hash = fnv_mix(self.hash, 33);
            self.tok_count += 1;
            true
        } else {
            false
        }
    }
}

fn main() {
    let buf = build_json_payload();
    let mut chk: u64 = 0;
    let iters = 20;
    for it in 0..iters {
        let mut p = JsonParser {
            buf: &buf,
            pos: 0,
            hash: FNV_OFFSET,
            num_sum: 0,
            str_len_sum: 0,
            tok_count: 0,
        };
        if !p.parse_value(0) {
            eprintln!("PARSE_FAIL iter={} pos={}", it, p.pos);
            std::process::exit(1);
        }
        let iter_chk = p.hash ^ p.num_sum ^ (p.str_len_sum << 16) ^ (p.tok_count << 32);
        chk = fnv_mix(chk, iter_chk.wrapping_add(it as u64));
    }
    println!("CHECKSUM={:016x}", chk);
}
