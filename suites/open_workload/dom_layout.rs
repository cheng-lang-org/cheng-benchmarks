const MAX_NODES: usize = 10000;
const NUM_FRAMES: usize = 20;
const DISP_BLOCK: i32 = 0;
const DISP_FLEX_ROW: i32 = 1;
const DISP_FLEX_COL: i32 = 2;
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

#[inline(always)]
fn clamp_i32(v: i32, lo: i32, hi: i32) -> i32 {
    if v < lo {
        lo
    } else if v > hi {
        hi
    } else {
        v
    }
}

struct DomArena {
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
    order: Vec<i32>,
    stack: Vec<i32>,
    count: usize,
}

impl DomArena {
    fn new() -> Self {
        Self {
            parent: vec![0; MAX_NODES],
            first_child: vec![-1; MAX_NODES],
            last_child: vec![-1; MAX_NODES],
            next_sib: vec![-1; MAX_NODES],
            display: vec![0; MAX_NODES],
            pref_w: vec![0; MAX_NODES],
            pref_h: vec![0; MAX_NODES],
            min_w: vec![0; MAX_NODES],
            max_w: vec![0; MAX_NODES],
            flex_grow: vec![0; MAX_NODES],
            pad: vec![0; MAX_NODES],
            margin: vec![0; MAX_NODES],
            x: vec![0; MAX_NODES],
            y: vec![0; MAX_NODES],
            w: vec![0; MAX_NODES],
            h: vec![0; MAX_NODES],
            dirty: vec![0; MAX_NODES],
            order: vec![0; MAX_NODES],
            stack: vec![0; MAX_NODES],
            count: 0,
        }
    }

    fn add_node(
        &mut self,
        parent: i32,
        display: i32,
        pw: i32,
        ph: i32,
        flex_grow: i32,
        pad: i32,
        margin: i32,
    ) -> i32 {
        let id = self.count;
        self.count += 1;
        self.parent[id] = parent;
        self.first_child[id] = -1;
        self.last_child[id] = -1;
        self.next_sib[id] = -1;
        self.display[id] = display;
        self.pref_w[id] = pw;
        self.pref_h[id] = ph;
        self.min_w[id] = pw / 2;
        self.max_w[id] = pw * 3 + 64;
        self.flex_grow[id] = flex_grow;
        self.pad[id] = pad;
        self.margin[id] = margin;
        self.x[id] = 0;
        self.y[id] = 0;
        self.w[id] = pw;
        self.h[id] = ph;
        self.dirty[id] = 1;
        if parent >= 0 {
            let p = parent as usize;
            if self.first_child[p] < 0 {
                self.first_child[p] = id as i32;
            } else {
                let lc = self.last_child[p] as usize;
                self.next_sib[lc] = id as i32;
            }
            self.last_child[p] = id as i32;
        }
        id as i32
    }

    fn build_tree(&mut self) {
        let mut rng: u32 = 0x9E3779B9;
        self.count = 0;
        let root = self.add_node(-1, DISP_FLEX_COL, 1280, 720, 0, 8, 0);
        for _s in 0..20 {
            if self.count >= MAX_NODES {
                break;
            }
            let _rs = lcg_next(&mut rng) >> 16;
            let sec = self.add_node(root, DISP_FLEX_COL, 1264, 120, 1, 6, 4);
            for _r in 0..10 {
                if self.count >= MAX_NODES {
                    break;
                }
                let rr = lcg_next(&mut rng) >> 16;
                let rdisp = if (rr & 1) == 0 { DISP_FLEX_ROW } else { DISP_BLOCK };
                let row = self.add_node(sec, rdisp, 1240, 48, 1, 4, 2);
                for _c in 0..6 {
                    if self.count >= MAX_NODES {
                        break;
                    }
                    let rc = lcg_next(&mut rng) >> 16;
                    let card = self.add_node(
                        row,
                        DISP_FLEX_COL,
                        180 + (rc & 63) as i32,
                        36,
                        1 + (rc & 3) as i32,
                        4,
                        2,
                    );
                    for _l in 0..7 {
                        if self.count >= MAX_NODES {
                            break;
                        }
                        let rl = lcg_next(&mut rng) >> 16;
                        self.add_node(
                            card,
                            DISP_BLOCK,
                            40 + (rl & 127) as i32,
                            16 + (rl & 15) as i32,
                            (rl & 1) as i32,
                            2,
                            1,
                        );
                    }
                }
            }
        }
        while self.count < MAX_NODES {
            let rl = lcg_next(&mut rng) >> 16;
            self.add_node(root, DISP_BLOCK, 64 + (rl & 63) as i32, 20, 0, 2, 1);
        }
    }

    fn collect_dirty_preorder(&mut self, root: usize) -> usize {
        if self.dirty[root] == 0 {
            return 0;
        }
        let mut sp = 0usize;
        let mut n = 0usize;
        self.stack[sp] = root as i32;
        sp += 1;
        while sp > 0 {
            sp -= 1;
            let u = self.stack[sp] as usize;
            self.order[n] = u as i32;
            n += 1;
            let mut c = self.first_child[u];
            while c >= 0 {
                let ci = c as usize;
                if self.dirty[ci] != 0 {
                    self.stack[sp] = c;
                    sp += 1;
                }
                c = self.next_sib[ci];
            }
        }
        n
    }

    fn layout_dirty_pass(&mut self) {
        let n = self.collect_dirty_preorder(0);
        for i in (0..n).rev() {
            let u = self.order[i] as usize;
            let fc = self.first_child[u];
            if fc < 0 {
                self.w[u] = clamp_i32(self.pref_w[u], self.min_w[u], self.max_w[u]);
                self.h[u] = self.pref_h[u];
                continue;
            }
            let pad2 = self.pad[u] * 2;
            let disp = self.display[u];
            let mut sum_w = 0i32;
            let mut max_w = 0i32;
            let mut sum_h = 0i32;
            let mut max_h = 0i32;
            let mut c = fc;
            while c >= 0 {
                let ci = c as usize;
                let m2 = self.margin[ci] * 2;
                let cw = self.w[ci] + m2;
                let ch = self.h[ci] + m2;
                sum_w += cw;
                if cw > max_w {
                    max_w = cw;
                }
                sum_h += ch;
                if ch > max_h {
                    max_h = ch;
                }
                c = self.next_sib[ci];
            }
            if disp == DISP_FLEX_ROW {
                self.w[u] = clamp_i32(sum_w + pad2, self.min_w[u], self.max_w[u]);
                self.h[u] = max_h + pad2;
            } else {
                self.w[u] = clamp_i32(max_w + pad2, self.min_w[u], self.max_w[u]);
                self.h[u] = sum_h + pad2;
            }
        }
        for i in 0..n {
            let u = self.order[i] as usize;
            let fc = self.first_child[u];
            if fc < 0 {
                self.dirty[u] = 0;
                continue;
            }
            let pad = self.pad[u];
            let inner_x = self.x[u] + pad;
            let inner_y = self.y[u] + pad;
            let inner_w = (self.w[u] - pad * 2).max(0);
            let inner_h = (self.h[u] - pad * 2).max(0);
            let disp = self.display[u];
            if disp == DISP_FLEX_ROW {
                let mut total_grow = 0i32;
                let mut used_w = 0i32;
                let mut c = fc;
                while c >= 0 {
                    let ci = c as usize;
                    used_w += self.w[ci] + self.margin[ci] * 2;
                    total_grow += self.flex_grow[ci];
                    c = self.next_sib[ci];
                }
                let remain = inner_w - used_w;
                let mut cx = inner_x;
                c = fc;
                while c >= 0 {
                    let ci = c as usize;
                    let m = self.margin[ci];
                    let grow_add = if remain > 0 && total_grow > 0 && self.flex_grow[ci] > 0 {
                        (remain * self.flex_grow[ci]) / total_grow
                    } else {
                        0
                    };
                    self.x[ci] = cx + m;
                    self.y[ci] = inner_y + m;
                    self.w[ci] = clamp_i32(self.w[ci] + grow_add, self.min_w[ci], self.max_w[ci]);
                    cx += self.w[ci] + m * 2;
                    c = self.next_sib[ci];
                }
            } else {
                let mut total_grow = 0i32;
                let mut used_h = 0i32;
                let mut c = fc;
                while c >= 0 {
                    let ci = c as usize;
                    used_h += self.h[ci] + self.margin[ci] * 2;
                    total_grow += self.flex_grow[ci];
                    c = self.next_sib[ci];
                }
                let remain = inner_h - used_h;
                let mut cy = inner_y;
                c = fc;
                while c >= 0 {
                    let ci = c as usize;
                    let m = self.margin[ci];
                    let grow_add =
                        if remain > 0 && total_grow > 0 && self.flex_grow[ci] > 0 && disp == DISP_FLEX_COL {
                            (remain * self.flex_grow[ci]) / total_grow
                        } else {
                            0
                        };
                    self.x[ci] = inner_x + m;
                    self.y[ci] = cy + m;
                    self.h[ci] = self.h[ci] + grow_add;
                    if self.w[ci] > inner_w - m * 2 && inner_w > m * 2 {
                        self.w[ci] = inner_w - m * 2;
                    }
                    cy += self.h[ci] + m * 2;
                    c = self.next_sib[ci];
                }
            }
            self.dirty[u] = 0;
        }
    }

    fn mark_dirty_up(&mut self, mut cur: i32) {
        while cur >= 0 && self.dirty[cur as usize] == 0 {
            self.dirty[cur as usize] = 1;
            cur = self.parent[cur as usize];
        }
    }
}

fn main() {
    let mut dom = DomArena::new();
    dom.build_tree();
    let mut rng: u32 = 0xDEADBEEF;
    let mut chk = FNV_OFFSET;
    for frame in 0..NUM_FRAMES {
        if frame > 0 {
            for _m in 0..500 {
                let r = lcg_next(&mut rng) >> 16;
                let id = (r as usize) % dom.count;
                dom.pref_w[id] = 32 + ((r >> 3) & 255) as i32;
                dom.pref_h[id] = 12 + ((r >> 6) & 63) as i32;
                dom.mark_dirty_up(id as i32);
            }
        }
        dom.layout_dirty_pass();
        let mut fh = FNV_OFFSET;
        for i in 0..dom.count {
            let pack = (dom.x[i] as u32 as u64)
                ^ ((dom.y[i] as u32 as u64) << 16)
                ^ ((dom.w[i] as u32 as u64) << 32)
                ^ ((dom.h[i] as u32 as u64) << 48);
            fh = fnv_mix(fh, pack);
        }
        chk = fnv_mix(chk, fh);
    }
    println!("CHECKSUM={:016x}", chk);
}
