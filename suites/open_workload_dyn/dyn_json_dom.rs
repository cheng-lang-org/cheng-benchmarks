#[derive(Clone, Copy)]
struct JsonNode {
    kind: i32,
    key_off: i32,
    key_len: i32,
    str_off: i32,
    str_len: i32,
    int_val: i64,
    first_child: i32,
    next_sib: i32,
}

#[inline(always)]
fn lcg_next(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

#[inline(always)]
fn fnv_mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(1099511628211)
}

fn append_i32(buf: &mut Vec<u8>, v: i32) {
    let mut digits = [0u8; 16];
    let mut n = 0usize;
    let mut u: u32 = if v < 0 {
        buf.push(b'-');
        (0i32.wrapping_sub(v)) as u32
    } else {
        v as u32
    };
    if u == 0 {
        buf.push(b'0');
        return;
    }
    while u > 0 && n < 16 {
        let q = u / 10;
        digits[n] = (48 + (u - q * 10)) as u8;
        n += 1;
        u = q;
    }
    while n > 0 {
        n -= 1;
        buf.push(digits[n]);
    }
}

fn append_i64(buf: &mut Vec<u8>, v: i64) {
    let mut digits = [0u8; 24];
    let mut n = 0usize;
    let mut u: u64 = if v < 0 {
        buf.push(b'-');
        (0i64.wrapping_sub(v)) as u64
    } else {
        v as u64
    };
    if u == 0 {
        buf.push(b'0');
        return;
    }
    while u > 0 && n < 24 {
        let q = u / 10;
        digits[n] = (48 + (u - q * 10)) as u8;
        n += 1;
        u = q;
    }
    while n > 0 {
        n -= 1;
        buf.push(digits[n]);
    }
}

fn append_span(dst: &mut Vec<u8>, src: &[u8], off: i32, len: i32) {
    let start = off as usize;
    let end = start + (len as usize);
    for i in start..end {
        dst.push(src[i]);
    }
}

fn build_json_doc(buf: &mut Vec<u8>, seed: &mut u32, item_count: i32) {
    buf.reserve(1024);
    buf.extend_from_slice(b"{\"items\":[");
    for i in 0..item_count {
        if i > 0 {
            buf.push(b',');
        }
        let r1 = lcg_next(seed);
        let r2 = lcg_next(seed);
        let id_val = i * 3 + (r1 & 7) as i32;
        let score_val = ((r2 >> 8) & 65535) as i32 - 12000;
        let ok_flag = ((r1 >> 16) & 1) == 0;
        buf.extend_from_slice(b"{\"id\":");
        append_i32(buf, id_val);
        buf.extend_from_slice(b",\"name\":\"item_");
        append_i32(buf, i);
        buf.extend_from_slice(b"\",\"ok\":");
        buf.extend_from_slice(if ok_flag { b"true" } else { b"false" });
        buf.extend_from_slice(b",\"score\":");
        append_i32(buf, score_val);
        buf.extend_from_slice(b",\"tags\":[\"t");
        append_i32(buf, (r1 & 15) as i32);
        buf.extend_from_slice(b"\",\"t");
        append_i32(buf, ((r2 >> 4) & 15) as i32);
        buf.extend_from_slice(b"\"]}");
    }
    buf.extend_from_slice(b"]}");
}

fn skip_ws(buf: &[u8], pos: &mut usize) {
    while *pos < buf.len() {
        match buf[*pos] {
            b' ' | b'\n' | b'\r' | b'\t' => *pos += 1,
            _ => return,
        }
    }
}

fn alloc_node(nodes: &mut Vec<JsonNode>, kind: i32) -> i32 {
    let id = nodes.len() as i32;
    nodes.push(JsonNode {
        kind,
        key_off: 0,
        key_len: 0,
        str_off: 0,
        str_len: 0,
        int_val: 0,
        first_child: -1,
        next_sib: -1,
    });
    id
}

fn parse_str_span(buf: &[u8], pos: &mut usize) -> (i32, i32) {
    *pos += 1;
    let start = *pos;
    while *pos < buf.len() && buf[*pos] != b'"' {
        *pos += 1;
    }
    let off = start as i32;
    let len = (*pos - start) as i32;
    if *pos < buf.len() {
        *pos += 1;
    }
    (off, len)
}

fn parse_value(buf: &[u8], pos: &mut usize, nodes: &mut Vec<JsonNode>) -> i32 {
    skip_ws(buf, pos);
    if *pos >= buf.len() {
        return -1;
    }
    let c = buf[*pos];
    if c == b'{' {
        let obj_id = alloc_node(nodes, 5);
        *pos += 1;
        skip_ws(buf, pos);
        let mut last_child = -1i32;
        if *pos < buf.len() && buf[*pos] == b'}' {
            *pos += 1;
            return obj_id;
        }
        while *pos < buf.len() {
            skip_ws(buf, pos);
            let (k_off, k_len) = parse_str_span(buf, pos);
            skip_ws(buf, pos);
            if *pos < buf.len() && buf[*pos] == b':' {
                *pos += 1;
            }
            let val_id = parse_value(buf, pos, nodes);
            if val_id >= 0 {
                let idx = val_id as usize;
                nodes[idx].key_off = k_off;
                nodes[idx].key_len = k_len;
                if last_child < 0 {
                    nodes[obj_id as usize].first_child = val_id;
                } else {
                    nodes[last_child as usize].next_sib = val_id;
                }
                last_child = val_id;
            }
            skip_ws(buf, pos);
            if *pos < buf.len() && buf[*pos] == b',' {
                *pos += 1;
            } else {
                if *pos < buf.len() && buf[*pos] == b'}' {
                    *pos += 1;
                }
                break;
            }
        }
        obj_id
    } else if c == b'[' {
        let arr_id = alloc_node(nodes, 4);
        *pos += 1;
        skip_ws(buf, pos);
        let mut last_child = -1i32;
        if *pos < buf.len() && buf[*pos] == b']' {
            *pos += 1;
            return arr_id;
        }
        while *pos < buf.len() {
            let elem_id = parse_value(buf, pos, nodes);
            if elem_id >= 0 {
                if last_child < 0 {
                    nodes[arr_id as usize].first_child = elem_id;
                } else {
                    nodes[last_child as usize].next_sib = elem_id;
                }
                last_child = elem_id;
            }
            skip_ws(buf, pos);
            if *pos < buf.len() && buf[*pos] == b',' {
                *pos += 1;
            } else {
                if *pos < buf.len() && buf[*pos] == b']' {
                    *pos += 1;
                }
                break;
            }
        }
        arr_id
    } else if c == b'"' {
        let s_id = alloc_node(nodes, 3);
        let (s_off, s_len) = parse_str_span(buf, pos);
        nodes[s_id as usize].str_off = s_off;
        nodes[s_id as usize].str_len = s_len;
        s_id
    } else if c == b't' {
        let b_id = alloc_node(nodes, 1);
        nodes[b_id as usize].int_val = 1;
        *pos += 4;
        b_id
    } else if c == b'f' {
        let b_id = alloc_node(nodes, 1);
        nodes[b_id as usize].int_val = 0;
        *pos += 5;
        b_id
    } else if c == b'n' {
        let n_id = alloc_node(nodes, 0);
        *pos += 4;
        n_id
    } else {
        let i_id = alloc_node(nodes, 2);
        let mut neg = false;
        if *pos < buf.len() && buf[*pos] == b'-' {
            neg = true;
            *pos += 1;
        }
        let mut acc: i64 = 0;
        while *pos < buf.len() {
            let d = buf[*pos];
            if d >= b'0' && d <= b'9' {
                acc = acc * 10 + (d - b'0') as i64;
                *pos += 1;
            } else {
                break;
            }
        }
        if neg {
            acc = -acc;
        }
        nodes[i_id as usize].int_val = acc;
        i_id
    }
}

fn serialize_dom(nodes: &[JsonNode], src: &[u8], id: i32, out_buf: &mut Vec<u8>) {
    let node = nodes[id as usize];
    match node.kind {
        0 => out_buf.extend_from_slice(b"null"),
        1 => out_buf.extend_from_slice(if node.int_val != 0 { b"true" } else { b"false" }),
        2 => append_i64(out_buf, node.int_val),
        3 => {
            out_buf.push(b'"');
            append_span(out_buf, src, node.str_off, node.str_len);
            out_buf.push(b'"');
        }
        4 => {
            out_buf.push(b'[');
            let mut c = node.first_child;
            let mut first = true;
            while c >= 0 {
                if !first {
                    out_buf.push(b',');
                }
                first = false;
                serialize_dom(nodes, src, c, out_buf);
                c = nodes[c as usize].next_sib;
            }
            out_buf.push(b']');
        }
        _ => {
            out_buf.push(b'{');
            let mut c = node.first_child;
            let mut first = true;
            while c >= 0 {
                if !first {
                    out_buf.push(b',');
                }
                first = false;
                let cn = nodes[c as usize];
                out_buf.push(b'"');
                append_span(out_buf, src, cn.key_off, cn.key_len);
                out_buf.push(b'"');
                out_buf.push(b':');
                serialize_dom(nodes, src, c, out_buf);
                c = cn.next_sib;
            }
            out_buf.push(b'}');
        }
    }
}

fn run_json_round(round_idx: i32, seed: &mut u32) -> u64 {
    let mut json_buf: Vec<u8> = Vec::new();
    build_json_doc(&mut json_buf, seed, 500 + (round_idx & 63));
    let mut nodes: Vec<JsonNode> = Vec::new();
    nodes.reserve(256);
    let mut pos = 0usize;
    let root_id = parse_value(&json_buf, &mut pos, &mut nodes);
    let mut out_buf: Vec<u8> = Vec::new();
    out_buf.reserve(json_buf.len());
    if root_id >= 0 {
        serialize_dom(&nodes, &json_buf, root_id, &mut out_buf);
    }
    let mut h: u64 = 14695981039346656037;
    h = fnv_mix(h, nodes.len() as u64);
    h = fnv_mix(h, out_buf.len() as u64);
    for node in &nodes {
        h = fnv_mix(h, node.kind as u64);
        h = fnv_mix(h, node.int_val as u64);
    }
    for &b in &out_buf {
        h = fnv_mix(h, b as u64);
    }
    h
}

fn main() {
    let mut seed: u32 = 0xCAFEBABE;
    let mut chk: u64 = 14695981039346656037;
    for r in 0..40 {
        chk = fnv_mix(chk, run_json_round(r, &mut seed));
    }
    println!("CHECKSUM={:016x}", chk);
}
