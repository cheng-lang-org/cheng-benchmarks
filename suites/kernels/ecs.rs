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

#[derive(Clone, Copy)]
struct NlbEntity {
    px: i64,
    py: i64,
    vx: i64,
    vy: i64,
    mass: i32,
    flags: i32,
}

#[inline(never)]
fn nlb_q7x_ecs_tick(e: &mut NlbEntity, drag: i64) {
    if (e.flags & 1) == 0 {
        return;
    }
    e.px = e.px.wrapping_add(e.vx);
    e.py = e.py.wrapping_add(e.vy);
    if e.px > 100000 || e.px < -100000 {
        e.vx = -e.vx;
    }
    if e.py > 100000 || e.py < -100000 {
        e.vy = -e.vy;
    }
    e.vx = e.vx - (e.vx / drag) + ((e.mass & 3) as i64);
    e.vy = e.vy - (e.vy / drag) - (((e.mass >> 2) & 3) as i64);
}

#[inline]
fn nlb_q7x_ecs_hash(e: NlbEntity) -> u64 {
    (e.px.wrapping_mul(1315423911) as u64)
        ^ (e.py.wrapping_mul(2654435761) as u64)
        ^ (e.vx.wrapping_add(e.vy) as u64)
}

fn main() {
    let mut ents = [NlbEntity {
        px: 0,
        py: 0,
        vx: 0,
        vy: 0,
        mass: 0,
        flags: 0,
    }; 512];
    for i in 0..512 {
        let ii = i as i32;
        ents[i].px = (ii * 17) as i64;
        ents[i].py = (ii * 31 - 4000) as i64;
        ents[i].vx = ((ii & 15) - 7) as i64;
        ents[i].vy = (((ii >> 4) & 15) - 8) as i64;
        ents[i].mass = (ii & 31) + 1;
        ents[i].flags = 1 + (ii & 3);
    }
    let ticks = 2000;
    let t0 = nlb_mono_ns();
    for t in 0..ticks {
        let drag = (16 + (t & 7)) as i64;
        for i in 0..512 {
            nlb_q7x_ecs_tick(&mut ents[i], drag);
        }
    }
    let dt = nlb_mono_ns().wrapping_sub(t0);
    let mut chk: u64 = 0;
    for i in 0..512 {
        chk ^= nlb_q7x_ecs_hash(ents[i]);
    }
    println!("CHK={}\nNS_={}", chk, dt);
}
