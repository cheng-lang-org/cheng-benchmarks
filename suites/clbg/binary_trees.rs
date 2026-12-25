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
fn clbg_bt_build(bt_left: &mut [i32], bt_right: &mut [i32], pool_top: &mut i32, depth: i32) -> i32 {
    let root = *pool_top;
    let mut next = *pool_top + 1;
    let mut stk_node = [0i32; 64];
    let mut stk_depth = [0i32; 64];
    stk_node[0] = root;
    stk_depth[0] = depth;
    let mut sp: usize = 1;
    while sp > 0 {
        sp -= 1;
        let node = stk_node[sp] as usize;
        let d = stk_depth[sp];
        if d <= 0 {
            bt_left[node] = -1;
            bt_right[node] = -1;
        } else {
            let l = next;
            let r = next + 1;
            next += 2;
            bt_left[node] = l;
            bt_right[node] = r;
            stk_node[sp] = r;
            stk_depth[sp] = d - 1;
            sp += 1;
            stk_node[sp] = l;
            stk_depth[sp] = d - 1;
            sp += 1;
        }
    }
    *pool_top = next;
    root
}

#[inline(never)]
fn clbg_bt_check(bt_left: &[i32], bt_right: &[i32], root: i32) -> i32 {
    let mut stk = [0i32; 64];
    stk[0] = root;
    let mut sp: usize = 1;
    let mut acc: i32 = 0;
    while sp > 0 {
        sp -= 1;
        let n = stk[sp] as usize;
        acc += 1;
        let l = bt_left[n];
        if l >= 0 {
            stk[sp] = l;
            sp += 1;
            stk[sp] = bt_right[n];
            sp += 1;
        }
    }
    acc
}

#[inline]
fn clbg_bt_mix(h: u64, x: u64) -> u64 {
    let mut z = h ^ x.wrapping_add(0x9E3779B97F4A7C15u64);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9u64);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EBu64);
    z ^ (z >> 31)
}

#[inline(never)]
fn clbg_binary_trees_run(bt_left: &mut [i32], bt_right: &mut [i32]) -> u64 {
    let min_depth: i32 = 4;
    let max_depth: i32 = 15;
    let stretch_depth = max_depth + 1;
    let mut chk: u64 = 0xCBF29CE484222325u64;
    let mut pool_top: i32 = 0;
    let stretch_root = clbg_bt_build(bt_left, bt_right, &mut pool_top, stretch_depth);
    let stretch_chk = clbg_bt_check(bt_left, bt_right, stretch_root);
    chk = clbg_bt_mix(chk, stretch_chk as u64);
    pool_top = 0;
    let long_root = clbg_bt_build(bt_left, bt_right, &mut pool_top, max_depth);
    let long_base = pool_top;
    let mut depth = min_depth;
    while depth <= max_depth {
        let iterations = 1i32 << (max_depth - depth + min_depth);
        let mut check_sum: i32 = 0;
        for _ in 0..iterations {
            pool_top = long_base;
            let r = clbg_bt_build(bt_left, bt_right, &mut pool_top, depth);
            check_sum += clbg_bt_check(bt_left, bt_right, r);
        }
        chk = clbg_bt_mix(chk, ((iterations as u64) << 32) | ((check_sum as u32) as u64));
        depth += 2;
    }
    let long_chk = clbg_bt_check(bt_left, bt_right, long_root);
    chk = clbg_bt_mix(chk, long_chk as u64);
    chk
}

fn main() {
    let mut bt_left = vec![0i32; 131072];
    let mut bt_right = vec![0i32; 131072];
    let t0 = nlb_mono_ns();
    let chk = clbg_binary_trees_run(&mut bt_left, &mut bt_right);
    let dt = nlb_mono_ns().wrapping_sub(t0);
    println!("CHK={}\nNS_={}", chk, dt);
}
