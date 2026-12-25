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
fn mbj_mono_ns() -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        clock_gettime(6, &mut ts);
    }
    (ts.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(ts.tv_nsec as u64)
}

#[derive(Clone, Copy)]
struct JsonNode {
    kind: i32,
    int_val: i64,
    str_off: i32,
    str_len: i32,
    key_off: i32,
    key_len: i32,
    first_child: i32,
    next_sibling: i32,
}

impl JsonNode {
    const fn empty() -> Self {
        Self {
            kind: 0,
            int_val: 0,
            str_off: 0,
            str_len: 0,
            key_off: 0,
            key_len: 0,
            first_child: -1,
            next_sibling: -1,
        }
    }
}

struct JsonDoc {
    nodes: [JsonNode; 256],
    node_count: i32,
    src: [u8; 4096],
    src_len: i32,
    pos: i32,
    err: i32,
}

impl JsonDoc {
    fn new() -> Box<Self> {
        Box::new(Self {
            nodes: [JsonNode::empty(); 256],
            node_count: 0,
            src: [0u8; 4096],
            src_len: 0,
            pos: 0,
            err: 0,
        })
    }
}

#[inline(always)]
fn mbj_emit_byte(buf: &mut [u8; 4096], pos: &mut i32, b: i32) {
    if *pos < 4096 {
        buf[*pos as usize] = (b & 255) as u8;
        *pos += 1;
    }
}

#[inline(always)]
fn mbj_emit_lit(buf: &mut [u8; 4096], pos: &mut i32, a: i32, b: i32, c: i32, d: i32) {
    mbj_emit_byte(buf, pos, a);
    mbj_emit_byte(buf, pos, b);
    mbj_emit_byte(buf, pos, c);
    mbj_emit_byte(buf, pos, d);
}

fn mbj_emit_int(buf: &mut [u8; 4096], pos: &mut i32, v: i64) {
    let mut digits = [0u8; 24];
    let mut n: usize = 0;
    let mut cur = v;
    if cur < 0 {
        mbj_emit_byte(buf, pos, 45);
        cur = -cur;
    }
    if cur == 0 {
        mbj_emit_byte(buf, pos, 48);
        return;
    }
    while cur > 0 && n < 24 {
        let q = cur / 10;
        let r = cur - q * 10;
        digits[n] = (48 + r as i32) as u8;
        n += 1;
        cur = q;
    }
    let mut i = n as i32 - 1;
    while i >= 0 {
        mbj_emit_byte(buf, pos, digits[i as usize] as i32);
        i -= 1;
    }
}

fn mbj_build_input(buf: &mut [u8; 4096], seed: u32) -> i32 {
    let mut p: i32 = 0;
    let mut s = seed;
    mbj_emit_byte(buf, &mut p, 123);
    mbj_emit_byte(buf, &mut p, 34);
    mbj_emit_byte(buf, &mut p, 105);
    mbj_emit_byte(buf, &mut p, 100);
    mbj_emit_byte(buf, &mut p, 34);
    mbj_emit_byte(buf, &mut p, 58);
    s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    mbj_emit_int(buf, &mut p, (s & 65535) as i64);
    mbj_emit_byte(buf, &mut p, 44);
    mbj_emit_byte(buf, &mut p, 34);
    mbj_emit_lit(buf, &mut p, 97, 99, 116, 118);
    mbj_emit_byte(buf, &mut p, 34);
    mbj_emit_byte(buf, &mut p, 58);
    if (s & 1) == 0 {
        mbj_emit_lit(buf, &mut p, 116, 114, 117, 101);
    } else {
        mbj_emit_lit(buf, &mut p, 102, 97, 108, 115);
        mbj_emit_byte(buf, &mut p, 101);
    }
    mbj_emit_byte(buf, &mut p, 44);
    mbj_emit_byte(buf, &mut p, 34);
    mbj_emit_lit(buf, &mut p, 114, 101, 99, 115);
    mbj_emit_byte(buf, &mut p, 34);
    mbj_emit_byte(buf, &mut p, 58);
    mbj_emit_byte(buf, &mut p, 91);
    for i in 0..10 {
        if i > 0 {
            mbj_emit_byte(buf, &mut p, 44);
        }
        s = s.wrapping_mul(1664525).wrapping_add(1013904223);
        mbj_emit_byte(buf, &mut p, 123);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 117);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 58);
        mbj_emit_int(buf, &mut p, (i * 100) as i64 + ((s >> 16) & 255) as i64 - 128);
        mbj_emit_byte(buf, &mut p, 44);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 115);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 58);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 110);
        mbj_emit_byte(buf, &mut p, 97 + (((s >> 8) & 15) as i32));
        mbj_emit_byte(buf, &mut p, 92);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 48 + (i & 7));
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 44);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 111);
        mbj_emit_byte(buf, &mut p, 107);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 58);
        if (i & 1) == 0 {
            mbj_emit_lit(buf, &mut p, 116, 114, 117, 101);
        } else {
            mbj_emit_lit(buf, &mut p, 110, 117, 108, 108);
        }
        mbj_emit_byte(buf, &mut p, 44);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 97);
        mbj_emit_byte(buf, &mut p, 34);
        mbj_emit_byte(buf, &mut p, 58);
        mbj_emit_byte(buf, &mut p, 91);
        for j in 0..4 {
            if j > 0 {
                mbj_emit_byte(buf, &mut p, 44);
            }
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            mbj_emit_int(buf, &mut p, ((s >> 20) & 1023) as i64);
        }
        mbj_emit_byte(buf, &mut p, 93);
        mbj_emit_byte(buf, &mut p, 125);
    }
    mbj_emit_byte(buf, &mut p, 93);
    mbj_emit_byte(buf, &mut p, 125);
    p
}

#[inline(always)]
fn mbj_skip_ws(doc: &mut JsonDoc) {
    while doc.pos < doc.src_len {
        let c = doc.src[doc.pos as usize] as i32;
        if c == 32 || c == 10 || c == 13 || c == 9 {
            doc.pos += 1;
        } else {
            break;
        }
    }
}

fn mbj_alloc_node(doc: &mut JsonDoc, kind: i32) -> i32 {
    if doc.node_count >= 256 {
        doc.err = 1;
        return -1;
    }
    let idx = doc.node_count;
    doc.node_count += 1;
    doc.nodes[idx as usize] = JsonNode {
        kind,
        int_val: 0,
        str_off: 0,
        str_len: 0,
        key_off: 0,
        key_len: 0,
        first_child: -1,
        next_sibling: -1,
    };
    idx
}

fn mbj_parse_string_span(doc: &mut JsonDoc, out_off: &mut i32, out_len: &mut i32) -> bool {
    if doc.pos >= doc.src_len || doc.src[doc.pos as usize] != 34 {
        doc.err = 2;
        return false;
    }
    doc.pos += 1;
    let start = doc.pos;
    while doc.pos < doc.src_len {
        let c = doc.src[doc.pos as usize] as i32;
        if c == 92 {
            doc.pos += 2;
            continue;
        }
        if c == 34 {
            *out_off = start;
            *out_len = doc.pos - start;
            doc.pos += 1;
            return true;
        }
        doc.pos += 1;
    }
    doc.err = 3;
    false
}

fn mbj_parse_value(doc: &mut JsonDoc) -> i32 {
    let mut stk_node = [0i32; 32];
    let mut stk_prev = [0i32; 32];
    let mut stk_kind = [0i32; 32];
    let mut sp: usize = 0;
    let mut root: i32 = -1;
    let mut has_key = false;
    let mut pend_k_off: i32 = 0;
    let mut pend_k_len: i32 = 0;
    loop {
        if doc.err != 0 { return -1; }
        if sp > 0 && !has_key {
            mbj_skip_ws(doc);
            if stk_prev[sp - 1] >= 0 {
                if doc.pos < doc.src_len && doc.src[doc.pos as usize] == 44 {
                    doc.pos += 1;
                } else if stk_kind[sp - 1] == 5 && doc.pos < doc.src_len && doc.src[doc.pos as usize] == 125 {
                    doc.pos += 1;
                    sp -= 1;
                    if sp == 0 { return root; }
                    continue;
                } else if stk_kind[sp - 1] == 4 && doc.pos < doc.src_len && doc.src[doc.pos as usize] == 93 {
                    doc.pos += 1;
                    sp -= 1;
                    if sp == 0 { return root; }
                    continue;
                } else {
                    doc.err = 7;
                    return -1;
                }
            } else {
                if stk_kind[sp - 1] == 5 && doc.pos < doc.src_len && doc.src[doc.pos as usize] == 125 {
                    doc.pos += 1;
                    sp -= 1;
                    if sp == 0 { return root; }
                    continue;
                }
                if stk_kind[sp - 1] == 4 && doc.pos < doc.src_len && doc.src[doc.pos as usize] == 93 {
                    doc.pos += 1;
                    sp -= 1;
                    if sp == 0 { return root; }
                    continue;
                }
            }
            if stk_kind[sp - 1] == 5 {
                mbj_skip_ws(doc);
                if !mbj_parse_string_span(doc, &mut pend_k_off, &mut pend_k_len) { return -1; }
                mbj_skip_ws(doc);
                if doc.pos >= doc.src_len || doc.src[doc.pos as usize] != 58 {
                    doc.err = 6;
                    return -1;
                }
                doc.pos += 1;
                has_key = true;
            }
        }
        mbj_skip_ws(doc);
        if doc.pos >= doc.src_len {
            doc.err = 5;
            return -1;
        }
        let c = doc.src[doc.pos as usize] as i32;
        let node_idx: i32;
        let mut push_kind: i32 = 0;
        if c == 123 {
            node_idx = mbj_alloc_node(doc, 5);
            doc.pos += 1;
            push_kind = 5;
        } else if c == 91 {
            node_idx = mbj_alloc_node(doc, 4);
            doc.pos += 1;
            push_kind = 4;
        } else if c == 34 {
            let mut s_off: i32 = 0;
            let mut s_len: i32 = 0;
            if !mbj_parse_string_span(doc, &mut s_off, &mut s_len) { return -1; }
            node_idx = mbj_alloc_node(doc, 3);
            if node_idx >= 0 {
                doc.nodes[node_idx as usize].str_off = s_off;
                doc.nodes[node_idx as usize].str_len = s_len;
            }
        } else if c == 116 {
            doc.pos += 4;
            node_idx = mbj_alloc_node(doc, 1);
            if node_idx >= 0 { doc.nodes[node_idx as usize].int_val = 1; }
        } else if c == 102 {
            doc.pos += 5;
            node_idx = mbj_alloc_node(doc, 1);
        } else if c == 110 {
            doc.pos += 4;
            node_idx = mbj_alloc_node(doc, 0);
        } else {
            let mut neg = false;
            if c == 45 {
                neg = true;
                doc.pos += 1;
            }
            let mut v: i64 = 0;
            while doc.pos < doc.src_len {
                let d = doc.src[doc.pos as usize] as i32;
                if d < 48 || d > 57 { break; }
                v = v * 10 + (d - 48) as i64;
                doc.pos += 1;
            }
            if neg { v = -v; }
            node_idx = mbj_alloc_node(doc, 2);
            if node_idx >= 0 { doc.nodes[node_idx as usize].int_val = v; }
        }
        if node_idx < 0 { return -1; }
        if sp == 0 {
            root = node_idx;
        } else {
            let p_node = stk_node[sp - 1];
            let prev = stk_prev[sp - 1];
            if has_key {
                doc.nodes[node_idx as usize].key_off = pend_k_off;
                doc.nodes[node_idx as usize].key_len = pend_k_len;
                has_key = false;
            }
            if prev < 0 {
                doc.nodes[p_node as usize].first_child = node_idx;
            } else {
                doc.nodes[prev as usize].next_sibling = node_idx;
            }
            stk_prev[sp - 1] = node_idx;
        }
        if push_kind != 0 {
            if sp >= 32 { doc.err = 4; return -1; }
            stk_node[sp] = node_idx;
            stk_prev[sp] = -1;
            stk_kind[sp] = push_kind;
            sp += 1;
        } else if sp == 0 {
            return root;
        }
    }
}

fn mbj_serialize_node(doc: &JsonDoc, root_idx: i32, out: &mut [u8; 4096], out_pos: &mut i32) {
    if root_idx < 0 { return; }
    let mut stk_cur = [0i32; 32];
    let mut stk_close = [0i32; 32];
    let mut stk_is_obj = [false; 32];
    let mut stk_first = [false; 32];
    let mut sp: usize = 1;
    stk_cur[0] = root_idx;
    stk_close[0] = 0;
    stk_is_obj[0] = false;
    stk_first[0] = true;
    while sp > 0 {
        let cur = stk_cur[sp - 1];
        if cur < 0 {
            let cl = stk_close[sp - 1];
            if cl != 0 { mbj_emit_byte(out, out_pos, cl); }
            sp -= 1;
            continue;
        }
        if stk_close[sp - 1] == 0 { stk_cur[sp - 1] = -1; }
        else { stk_cur[sp - 1] = doc.nodes[cur as usize].next_sibling; }
        if !stk_first[sp - 1] { mbj_emit_byte(out, out_pos, 44); }
        else { stk_first[sp - 1] = false; }
        if stk_is_obj[sp - 1] {
            mbj_emit_byte(out, out_pos, 34);
            let k_off = doc.nodes[cur as usize].key_off;
            let k_len = doc.nodes[cur as usize].key_len;
            for i in 0..k_len {
                mbj_emit_byte(out, out_pos, doc.src[(k_off + i) as usize] as i32);
            }
            mbj_emit_byte(out, out_pos, 34);
            mbj_emit_byte(out, out_pos, 58);
        }
        let nd = doc.nodes[cur as usize];
        if nd.kind == 0 {
            mbj_emit_lit(out, out_pos, 110, 117, 108, 108);
        } else if nd.kind == 1 {
            if nd.int_val != 0 {
                mbj_emit_lit(out, out_pos, 116, 114, 117, 101);
            } else {
                mbj_emit_lit(out, out_pos, 102, 97, 108, 115);
                mbj_emit_byte(out, out_pos, 101);
            }
        } else if nd.kind == 2 {
            mbj_emit_int(out, out_pos, nd.int_val);
        } else if nd.kind == 3 {
            mbj_emit_byte(out, out_pos, 34);
            for i in 0..nd.str_len {
                mbj_emit_byte(out, out_pos, doc.src[(nd.str_off + i) as usize] as i32);
            }
            mbj_emit_byte(out, out_pos, 34);
        } else if nd.kind == 4 {
            mbj_emit_byte(out, out_pos, 91);
            if sp < 32 {
                stk_cur[sp] = nd.first_child;
                stk_close[sp] = 93;
                stk_is_obj[sp] = false;
                stk_first[sp] = true;
                sp += 1;
            }
        } else if nd.kind == 5 {
            mbj_emit_byte(out, out_pos, 123);
            if sp < 32 {
                stk_cur[sp] = nd.first_child;
                stk_close[sp] = 125;
                stk_is_obj[sp] = true;
                stk_first[sp] = true;
                sp += 1;
            }
        }
    }
}

fn mbj_hash_doc(doc: &JsonDoc, out: &[u8; 4096], out_len: i32) -> u64 {
    let mut h: u64 = 14695981039346656037u64;
    for i in 0..out_len {
        h = (h ^ (out[i as usize] as u64)).wrapping_mul(1099511628211u64);
    }
    for i in 0..doc.node_count {
        let nd = doc.nodes[i as usize];
        h = (h ^ (nd.kind as u64) ^ (nd.int_val as u64)).wrapping_mul(1099511628211u64);
    }
    h ^ ((doc.node_count as u64) << 40)
}

fn main() {
    let mut doc1 = JsonDoc::new();
    let mut doc2 = JsonDoc::new();
    let mut ser = [0u8; 4096];
    let iters = 2000;
    let mut chk: u64 = 0;
    let t0 = mbj_mono_ns();
    for it in 0..iters {
        doc1.node_count = 0;
        doc1.pos = 0;
        doc1.err = 0;
        let seed = 0x13579BDFu32.wrapping_add((it as u32).wrapping_mul(7919));
        doc1.src_len = mbj_build_input(&mut doc1.src, seed);
        let root1 = mbj_parse_value(&mut doc1);
        let mut ser_len: i32 = 0;
        mbj_serialize_node(&doc1, root1, &mut ser, &mut ser_len);
        doc2.node_count = 0;
        doc2.pos = 0;
        doc2.err = 0;
        doc2.src_len = ser_len;
        doc2.src[..ser_len as usize].copy_from_slice(&ser[..ser_len as usize]);
        let _root2 = mbj_parse_value(&mut doc2);
        chk ^= mbj_hash_doc(&doc2, &ser, ser_len);
    }
    let dt = mbj_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
