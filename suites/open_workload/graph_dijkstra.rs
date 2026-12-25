const NUM_NODES: usize = 4096;
const OUT_DEG: usize = 6;
const NUM_EDGES: usize = NUM_NODES * OUT_DEG;
const HEAP_CAP: usize = 32768;
const INF_DIST: i32 = 0x3FFFFFFF;
const NUM_SRCS: i32 = 32;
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

fn build_graph() -> (Vec<i32>, Vec<i32>) {
    let mut to = vec![0i32; NUM_EDGES];
    let mut wt = vec![0i32; NUM_EDGES];
    let mut rng: u32 = 0x13572468;
    for u in 0..NUM_NODES {
        let base = u * OUT_DEG;
        for e in 0..OUT_DEG {
            let r1 = lcg_next(&mut rng) >> 16;
            let r2 = lcg_next(&mut rng) >> 16;
            let v = if e == 0 {
                ((u + 1) & (NUM_NODES - 1)) as i32
            } else {
                (r1 & (NUM_NODES as u32 - 1)) as i32
            };
            let w = 1 + (r2 % 1000) as i32;
            to[base + e] = v;
            wt[base + e] = w;
        }
    }
    (to, wt)
}

#[inline(always)]
fn heap_push(hd: &mut [i32], hu: &mut [i32], hsize: &mut usize, d: i32, u: i32) {
    let mut i = *hsize;
    if i >= HEAP_CAP {
        return;
    }
    *hsize = i + 1;
    while i > 0 {
        let p = (i - 1) >> 1;
        if hd[p] <= d {
            break;
        }
        hd[i] = hd[p];
        hu[i] = hu[p];
        i = p;
    }
    hd[i] = d;
    hu[i] = u;
}

#[inline(always)]
fn heap_pop(hd: &mut [i32], hu: &mut [i32], hsize: &mut usize) -> (i32, i32) {
    let od = hd[0];
    let ou = hu[0];
    let n = *hsize - 1;
    *hsize = n;
    if n == 0 {
        return (od, ou);
    }
    let d = hd[n];
    let u = hu[n];
    let mut i = 0usize;
    loop {
        let l = (i << 1) + 1;
        if l >= n {
            break;
        }
        let r = l + 1;
        let mut best = l;
        if r < n && hd[r] < hd[l] {
            best = r;
        }
        if hd[best] >= d {
            break;
        }
        hd[i] = hd[best];
        hu[i] = hu[best];
        i = best;
    }
    hd[i] = d;
    hu[i] = u;
    (od, ou)
}

fn dijkstra(
    to: &[i32],
    wt: &[i32],
    dist: &mut [i32],
    hd: &mut [i32],
    hu: &mut [i32],
    src: usize,
) -> u64 {
    dist.fill(INF_DIST);
    let mut hsize = 0usize;
    dist[src] = 0;
    heap_push(hd, hu, &mut hsize, 0, src as i32);
    while hsize > 0 {
        let (d, u) = heap_pop(hd, hu, &mut hsize);
        let ui = u as usize;
        if d > dist[ui] {
            continue;
        }
        let base = ui * OUT_DEG;
        for e in 0..OUT_DEG {
            let v = to[base + e] as usize;
            let nd = d + wt[base + e];
            if nd < dist[v] {
                dist[v] = nd;
                heap_push(hd, hu, &mut hsize, nd, v as i32);
            }
        }
    }
    let mut h = FNV_OFFSET;
    let mut reach: u64 = 0;
    let mut max_d: i32 = 0;
    for &di in dist.iter() {
        if di < INF_DIST {
            reach += 1;
            if di > max_d {
                max_d = di;
            }
            h = fnv_mix(h, di as u64);
        }
    }
    h ^ (reach << 32) ^ max_d as u64
}

fn main() {
    let (to, wt) = build_graph();
    let mut dist = vec![0i32; NUM_NODES];
    let mut hd = vec![0i32; HEAP_CAP];
    let mut hu = vec![0i32; HEAP_CAP];
    let mut chk = FNV_OFFSET;
    for s in 0..NUM_SRCS {
        let src = ((s * 127 + 19) as usize) & (NUM_NODES - 1);
        let r = dijkstra(&to, &wt, &mut dist, &mut hd, &mut hu, src);
        chk = fnv_mix(chk, r);
    }
    println!("CHECKSUM={:016x}", chk);
}
