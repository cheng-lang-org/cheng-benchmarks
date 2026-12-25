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
fn nlb_mono_ns() -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        clock_gettime(6, &mut ts);
    }
    (ts.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(ts.tv_nsec as u64)
}

#[inline(never)]
fn nlb_q7x_bfs(edges: &[i32; 4096], start: i32) -> u64 {
    let mut dist = [-1i32; 1024];
    let mut queue = [0i32; 1024];
    let mut head: usize = 0;
    let mut tail: usize = 0;
    dist[start as usize] = 0;
    queue[tail] = start;
    tail += 1;
    while head < tail {
        let u = queue[head] as usize;
        head += 1;
        let d = dist[u] + 1;
        let base = u << 2;
        for k in 0..4 {
            let v = edges[base + k] as usize;
            if dist[v] < 0 {
                dist[v] = d;
                queue[tail] = v as i32;
                tail += 1;
            }
        }
    }
    let mut sum: u64 = 0;
    for i in 0..1024 {
        if dist[i] >= 0 {
            sum = sum.wrapping_add((dist[i] as u64).wrapping_mul((i + 1) as u64));
        }
    }
    sum
}

fn main() {
    let mut edges = [0i32; 4096];
    let mut s: u32 = 0x2468ACE1u32;
    for i in 0..4096 {
        s = s.wrapping_mul(1664525u32).wrapping_add(1013904223u32);
        edges[i] = ((s >> 16) & 1023u32) as i32;
    }
    let iters = 500;
    let mut chk: u64 = 0;
    let t0 = nlb_mono_ns();
    for it in 0..iters {
        chk ^= nlb_q7x_bfs(&edges, (it & 1023) as i32);
    }
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
