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
fn mbb_mono_ns() -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        clock_gettime(6, &mut ts);
    }
    (ts.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(ts.tv_nsec as u64)
}

#[derive(Clone, Copy)]
struct BTreeNode {
    keys: [i64; 16],
    vals: [u64; 16],
    children: [i32; 16],
    n: i32,
    is_leaf: bool,
}

impl BTreeNode {
    const fn empty() -> Self {
        Self {
            keys: [0; 16],
            vals: [0; 16],
            children: [-1; 16],
            n: 0,
            is_leaf: true,
        }
    }
}

struct BTree {
    nodes: [BTreeNode; 512],
    node_count: i32,
    root: i32,
}

impl BTree {
    fn new() -> Box<Self> {
        Box::new(Self {
            nodes: [BTreeNode::empty(); 512],
            node_count: 0,
            root: -1,
        })
    }
}

fn mbb_alloc_node(tree: &mut BTree, is_leaf: bool) -> i32 {
    if tree.node_count >= 512 { return -1; }
    let idx = tree.node_count;
    tree.node_count += 1;
    let nd = &mut tree.nodes[idx as usize];
    nd.n = 0;
    nd.is_leaf = is_leaf;
    nd.keys = [0; 16];
    nd.vals = [0; 16];
    nd.children = [-1; 16];
    idx
}

fn mbb_init(tree: &mut BTree) {
    tree.node_count = 0;
    tree.root = mbb_alloc_node(tree, true);
}

fn mbb_search(tree: &BTree, key: i64, found: &mut bool) -> u64 {
    *found = false;
    let mut cur = tree.root;
    while cur >= 0 {
        let nd = &tree.nodes[cur as usize];
        let n = nd.n as usize;
        let mut i: usize = 0;
        while i < n && key > nd.keys[i] { i += 1; }
        if i < n && key == nd.keys[i] {
            *found = true;
            return nd.vals[i];
        }
        if nd.is_leaf { return 0; }
        cur = nd.children[i];
    }
    0
}

fn mbb_update(tree: &mut BTree, key: i64, val: u64) -> bool {
    let mut cur = tree.root;
    while cur >= 0 {
        let nd = &mut tree.nodes[cur as usize];
        let n = nd.n as usize;
        let mut i: usize = 0;
        while i < n && key > nd.keys[i] { i += 1; }
        if i < n && key == nd.keys[i] {
            nd.vals[i] = val;
            return true;
        }
        if nd.is_leaf { return false; }
        cur = nd.children[i];
    }
    false
}

fn mbb_split_child(tree: &mut BTree, x_idx: i32, i: i32) {
    let y_idx = tree.nodes[x_idx as usize].children[i as usize];
    let z_idx = mbb_alloc_node(tree, tree.nodes[y_idx as usize].is_leaf);
    if z_idx < 0 { return; }
    tree.nodes[z_idx as usize].n = 7;
    for j in 0..7 {
        tree.nodes[z_idx as usize].keys[j] = tree.nodes[y_idx as usize].keys[j + 8];
        tree.nodes[z_idx as usize].vals[j] = tree.nodes[y_idx as usize].vals[j + 8];
    }
    if !tree.nodes[y_idx as usize].is_leaf {
        for j in 0..8 {
            tree.nodes[z_idx as usize].children[j] = tree.nodes[y_idx as usize].children[j + 8];
        }
    }
    tree.nodes[y_idx as usize].n = 7;
    let xn = tree.nodes[x_idx as usize].n;
    let mut j = xn;
    while j >= i + 1 {
        tree.nodes[x_idx as usize].children[(j + 1) as usize] = tree.nodes[x_idx as usize].children[j as usize];
        j -= 1;
    }
    tree.nodes[x_idx as usize].children[(i + 1) as usize] = z_idx;
    j = xn - 1;
    while j >= i {
        tree.nodes[x_idx as usize].keys[(j + 1) as usize] = tree.nodes[x_idx as usize].keys[j as usize];
        tree.nodes[x_idx as usize].vals[(j + 1) as usize] = tree.nodes[x_idx as usize].vals[j as usize];
        j -= 1;
    }
    tree.nodes[x_idx as usize].keys[i as usize] = tree.nodes[y_idx as usize].keys[7];
    tree.nodes[x_idx as usize].vals[i as usize] = tree.nodes[y_idx as usize].vals[7];
    tree.nodes[x_idx as usize].n += 1;
}

fn mbb_insert(tree: &mut BTree, key: i64, val: u64) {
    if mbb_update(tree, key, val) { return; }
    let r = tree.root;
    if tree.nodes[r as usize].n == 15 {
        let s = mbb_alloc_node(tree, false);
        if s < 0 { return; }
        tree.root = s;
        tree.nodes[s as usize].children[0] = r;
        mbb_split_child(tree, s, 0);
    }
    let mut cur = tree.root;
    loop {
        if tree.nodes[cur as usize].is_leaf {
            let mut i = tree.nodes[cur as usize].n - 1;
            while i >= 0 && key < tree.nodes[cur as usize].keys[i as usize] {
                tree.nodes[cur as usize].keys[(i + 1) as usize] = tree.nodes[cur as usize].keys[i as usize];
                tree.nodes[cur as usize].vals[(i + 1) as usize] = tree.nodes[cur as usize].vals[i as usize];
                i -= 1;
            }
            tree.nodes[cur as usize].keys[(i + 1) as usize] = key;
            tree.nodes[cur as usize].vals[(i + 1) as usize] = val;
            tree.nodes[cur as usize].n += 1;
            return;
        }
        let mut i = tree.nodes[cur as usize].n - 1;
        while i >= 0 && key < tree.nodes[cur as usize].keys[i as usize] { i -= 1; }
        i += 1;
        let ch = tree.nodes[cur as usize].children[i as usize];
        if tree.nodes[ch as usize].n == 15 {
            mbb_split_child(tree, cur, i);
            if key > tree.nodes[cur as usize].keys[i as usize] { i += 1; }
        }
        cur = tree.nodes[cur as usize].children[i as usize];
    }
}

fn mbb_range_scan(tree: &BTree, lo: i64, hi: i64) -> u64 {
    let mut stk_node = [0i32; 16];
    let mut stk_idx = [0i32; 16];
    let mut sp: usize = 1;
    stk_node[0] = tree.root;
    stk_idx[0] = 0;
    let mut h: u64 = 14695981039346656037u64;
    while sp > 0 {
        let nd = stk_node[sp - 1];
        let idx = stk_idx[sp - 1];
        if nd < 0 { sp -= 1; continue; }
        let n = tree.nodes[nd as usize].n;
        if idx > n { sp -= 1; continue; }
        if idx < n {
            let k = tree.nodes[nd as usize].keys[idx as usize];
            if !tree.nodes[nd as usize].is_leaf && k >= lo {
                let ch = tree.nodes[nd as usize].children[idx as usize];
                stk_idx[sp - 1] = idx + 1;
                if k >= lo && k <= hi {
                    h = (h ^ (k as u64) ^ tree.nodes[nd as usize].vals[idx as usize]).wrapping_mul(1099511628211u64);
                }
                if ch >= 0 && sp < 16 {
                    stk_node[sp] = ch;
                    stk_idx[sp] = 0;
                    sp += 1;
                }
            } else {
                stk_idx[sp - 1] = idx + 1;
                if k >= lo && k <= hi {
                    h = (h ^ (k as u64) ^ tree.nodes[nd as usize].vals[idx as usize]).wrapping_mul(1099511628211u64);
                }
            }
        } else {
            sp -= 1;
            if !tree.nodes[nd as usize].is_leaf {
                let ch = tree.nodes[nd as usize].children[n as usize];
                if ch >= 0 && (n == 0 || tree.nodes[nd as usize].keys[(n - 1) as usize] <= hi) {
                    if sp < 16 {
                        stk_node[sp] = ch;
                        stk_idx[sp] = 0;
                        sp += 1;
                    }
                }
            }
        }
    }
    h
}

fn main() {
    let mut tree = BTree::new();
    let rounds = 20;
    let mut chk: u64 = 0;
    let t0 = mbb_mono_ns();
    for r in 0..rounds {
        mbb_init(&mut tree);
        let mut s = 0x9E3779B9u32.wrapping_add((r as u32).wrapping_mul(1337));
        for i in 0..1800 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = ((s >> 16) & 4095) as i64;
            let v = (s as u64).wrapping_mul(2654435761).wrapping_add(i as u64);
            mbb_insert(&mut tree, k, v);
        }
        for _ in 0..1200 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = ((s >> 16) & 4095) as i64;
            let mut found = false;
            let v = mbb_search(&tree, k, &mut found);
            if found { chk ^= v; }
            else { chk ^= (k + 1) as u64; }
        }
        for i in 0..600 {
            s = s.wrapping_mul(1664525).wrapping_add(1013904223);
            let k = ((s >> 16) & 4095) as i64;
            let v = (s as u64) ^ ((i * 31) as u64);
            mbb_insert(&mut tree, k, v);
        }
        for i in 0..20 {
            let lo = ((i * 193 + r * 37) & 2047) as i64;
            chk ^= mbb_range_scan(&tree, lo, lo + 300);
        }
    }
    let dt = mbb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
