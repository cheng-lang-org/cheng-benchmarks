#[inline(always)]
fn lcg_next(s: &mut u32) -> u32 {
    *s = s.wrapping_mul(1664525).wrapping_add(1013904223);
    *s
}

#[inline(always)]
fn fnv_mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(1099511628211)
}

#[inline(always)]
fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo { lo } else if v > hi { hi } else { v }
}

#[derive(Default)]
struct DomTree {
    parent: Vec<i32>,
    first_child: Vec<i32>,
    last_child: Vec<i32>,
    next_sib: Vec<i32>,
    display: Vec<i32>,
    pref_w: Vec<i32>,
    pref_h: Vec<i32>,
    min_w: Vec<i32>,
    max_w: Vec<i32>,
    flex_grow: Vec<i32>,
    pad: Vec<i32>,
    margin: Vec<i32>,
    x: Vec<i32>,
    y: Vec<i32>,
    w: Vec<i32>,
    h: Vec<i32>,
    dirty: Vec<u8>,
}

fn add_node(t: &mut DomTree, p: i32, disp: i32, pw: i32, ph: i32, fg: i32, pd: i32, mg: i32) -> i32 {
    let id = t.parent.len() as i32;
    t.parent.push(p);
    t.first_child.push(-1);
    t.last_child.push(-1);
    t.next_sib.push(-1);
    t.display.push(disp);
    t.pref_w.push(pw);
    t.pref_h.push(ph);
    t.min_w.push(pw / 2);
    t.max_w.push(pw * 3 + 64);
    t.flex_grow.push(fg);
    t.pad.push(pd);
    t.margin.push(mg);
    t.x.push(0);
    t.y.push(0);
    t.w.push(pw);
    t.h.push(ph);
    t.dirty.push(1);
    if p >= 0 {
        let pu = p as usize;
        if t.first_child[pu] < 0 {
            t.first_child[pu] = id;
        } else {
            let lc = t.last_child[pu] as usize;
            t.next_sib[lc] = id;
        }
        t.last_child[pu] = id;
    }
    id
}

fn build_tree(t: &mut DomTree) {
    let mut rng: u32 = 0x9E3779B9;
    let root = add_node(t, -1, 2, 1280, 720, 0, 8, 0);
    for _ in 0..20 {
        if t.parent.len() >= 12000 { break; }
        let _ = (lcg_next(&mut rng) >> 16) & 0xFFFF;
        let sec = add_node(t, root, 2, 1264, 120, 1, 6, 4);
        for _ in 0..10 {
            if t.parent.len() >= 12000 { break; }
            let rr = (lcg_next(&mut rng) >> 16) & 0xFFFF;
            let rdisp = if (rr & 1) == 0 { 1 } else { 0 };
            let row = add_node(t, sec, rdisp, 1240, 48, 1, 4, 2);
            for _ in 0..6 {
                if t.parent.len() >= 12000 { break; }
                let rc = (lcg_next(&mut rng) >> 16) & 0xFFFF;
                let card = add_node(t, row, 2, 180 + (rc & 63) as i32, 36, 1 + (rc & 3) as i32, 4, 2);
                for _ in 0..8 {
                    if t.parent.len() >= 12000 { break; }
                    let rl = (lcg_next(&mut rng) >> 16) & 0xFFFF;
                    let _ = add_node(t, card, 0, 40 + (rl & 127) as i32, 16 + (rl & 15) as i32, (rl & 1) as i32, 2, 1);
                }
            }
        }
    }
    while t.parent.len() < 12000 {
        let rl = (lcg_next(&mut rng) >> 16) & 0xFFFF;
        let _ = add_node(t, root, 0, 64 + (rl & 63) as i32, 20, 0, 2, 1);
    }
}

fn collect_dirty(t: &DomTree, order: &mut Vec<i32>, stack: &mut Vec<i32>) -> usize {
    if t.dirty[0] == 0 { return 0; }
    order.clear();
    stack.clear();
    stack.push(0);
    while let Some(u) = stack.pop() {
        order.push(u);
        let mut c = t.first_child[u as usize];
        while c >= 0 {
            if t.dirty[c as usize] != 0 {
                stack.push(c);
            }
            c = t.next_sib[c as usize];
        }
    }
    order.len()
}

fn layout_dirty_pass(t: &mut DomTree, order: &mut Vec<i32>, stack: &mut Vec<i32>) {
    let n = collect_dirty(t, order, stack);
    for i in (0..n).rev() {
        let u = order[i] as usize;
        let fc = t.first_child[u];
        if fc < 0 {
            t.w[u] = clamp_i32(t.pref_w[u], t.min_w[u], t.max_w[u]);
            t.h[u] = t.pref_h[u];
        } else {
            let pad2 = t.pad[u] * 2;
            let disp = t.display[u];
            let mut sum_w = 0;
            let mut max_w = 0;
            let mut sum_h = 0;
            let mut max_h = 0;
            let mut c = fc;
            while c >= 0 {
                let cu = c as usize;
                let m2 = t.margin[cu] * 2;
                let cw = t.w[cu] + m2;
                let ch = t.h[cu] + m2;
                sum_w += cw;
                if cw > max_w { max_w = cw; }
                sum_h += ch;
                if ch > max_h { max_h = ch; }
                c = t.next_sib[cu];
            }
            if disp == 1 {
                t.w[u] = clamp_i32(sum_w + pad2, t.min_w[u], t.max_w[u]);
                t.h[u] = max_h + pad2;
            } else {
                t.w[u] = clamp_i32(max_w + pad2, t.min_w[u], t.max_w[u]);
                t.h[u] = sum_h + pad2;
            }
        }
    }
    for j in 0..n {
        let u = order[j] as usize;
        let fc = t.first_child[u];
        if fc < 0 { t.dirty[u] = 0; continue; }
        let p = t.pad[u];
        let inner_x = t.x[u] + p;
        let inner_y = t.y[u] + p;
        let inner_w = (t.w[u] - p * 2).max(0);
        let inner_h = (t.h[u] - p * 2).max(0);
        let disp = t.display[u];
        if disp == 1 {
            let mut total_grow = 0;
            let mut used_w = 0;
            let mut c = fc;
            while c >= 0 {
                let cu = c as usize;
                used_w += t.w[cu] + t.margin[cu] * 2;
                total_grow += t.flex_grow[cu];
                c = t.next_sib[cu];
            }
            let remain = inner_w - used_w;
            let mut cx = inner_x;
            c = fc;
            while c >= 0 {
                let cu = c as usize;
                let m = t.margin[cu];
                let grow_add = if remain > 0 && total_grow > 0 && t.flex_grow[cu] > 0 {
                    (remain * t.flex_grow[cu]) / total_grow
                } else { 0 };
                t.x[cu] = cx + m;
                t.y[cu] = inner_y + m;
                t.w[cu] = clamp_i32(t.w[cu] + grow_add, t.min_w[cu], t.max_w[cu]);
                cx += t.w[cu] + m * 2;
                c = t.next_sib[cu];
            }
        } else {
            let mut total_grow = 0;
            let mut used_h = 0;
            let mut c = fc;
            while c >= 0 {
                let cu = c as usize;
                used_h += t.h[cu] + t.margin[cu] * 2;
                total_grow += t.flex_grow[cu];
                c = t.next_sib[cu];
            }
            let remain = inner_h - used_h;
            let mut cy = inner_y;
            c = fc;
            while c >= 0 {
                let cu = c as usize;
                let m = t.margin[cu];
                let grow_add = if remain > 0 && total_grow > 0 && t.flex_grow[cu] > 0 && disp == 2 {
                    (remain * t.flex_grow[cu]) / total_grow
                } else { 0 };
                t.x[cu] = inner_x + m;
                t.y[cu] = cy + m;
                t.h[cu] += grow_add;
                if t.w[cu] > inner_w - m * 2 && inner_w > m * 2 {
                    t.w[cu] = inner_w - m * 2;
                }
                cy += t.h[cu] + m * 2;
                c = t.next_sib[cu];
            }
        }
        t.dirty[u] = 0;
    }
}

fn mark_dirty_up(t: &mut DomTree, id: i32) {
    let mut cur = id;
    while cur >= 0 && t.dirty[cur as usize] == 0 {
        t.dirty[cur as usize] = 1;
        cur = t.parent[cur as usize];
    }
}

fn main() {
    let mut t = DomTree::default();
    let mut order: Vec<i32> = Vec::new();
    let mut stack: Vec<i32> = Vec::new();
    build_tree(&mut t);
    let mut rng: u32 = 0xDEADBEEF;
    let mut chk: u64 = 14695981039346656037;
    for frame in 0..24 {
        if frame > 0 {
            for _ in 0..100 {
                let r0 = (lcg_next(&mut rng) >> 16) & 0xFFFF;
                let p_id = (r0 % (t.parent.len() as u32)) as i32;
                let _ = add_node(&mut t, p_id, 0, 48 + (r0 & 63) as i32, 20 + ((r0 >> 4) & 15) as i32, 1, 2, 1);
                mark_dirty_up(&mut t, p_id);
            }
            for _ in 0..500 {
                let r = (lcg_next(&mut rng) >> 16) & 0xFFFF;
                let id = (r % (t.parent.len() as u32)) as usize;
                t.pref_w[id] = 32 + ((r >> 3) & 255) as i32;
                t.pref_h[id] = 12 + ((r >> 6) & 63) as i32;
                mark_dirty_up(&mut t, id as i32);
            }
        }
        layout_dirty_pass(&mut t, &mut order, &mut stack);
        let mut fh: u64 = 14695981039346656037;
        for i in 0..t.parent.len() {
            let pack = (t.x[i] as u32 as u64)
                ^ ((t.y[i] as u32 as u64) << 16)
                ^ ((t.w[i] as u32 as u64) << 32)
                ^ ((t.h[i] as u32 as u64) << 48);
            fh = fnv_mix(fh, pack);
        }
        chk = fnv_mix(chk, fh);
    }
    println!("CHECKSUM={:016x}", chk);
}
