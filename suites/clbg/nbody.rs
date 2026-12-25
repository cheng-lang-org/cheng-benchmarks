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
fn clbg_mono_ns() -> u64 {
    let mut ts = Timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe {
        clock_gettime(6, &mut ts);
    }
    (ts.tv_sec as u64).wrapping_mul(1_000_000_000).wrapping_add(ts.tv_nsec as u64)
}

fn clbg_nbody_offset_momentum(vx: &mut [f64; 5], vy: &mut [f64; 5], vz: &mut [f64; 5], mass: &[f64; 5]) {
    let mut px = 0.0f64;
    let mut py = 0.0f64;
    let mut pz = 0.0f64;
    for i in 0..5 {
        px += vx[i] * mass[i];
        py += vy[i] * mass[i];
        pz += vz[i] * mass[i];
    }
    let solar_mass = 4.0 * 3.141592653589793 * 3.141592653589793;
    vx[0] = -px / solar_mass;
    vy[0] = -py / solar_mass;
    vz[0] = -pz / solar_mass;
}

#[inline(never)]
fn clbg_nbody_advance(
    x: &mut [f64; 5],
    y: &mut [f64; 5],
    z: &mut [f64; 5],
    vx: &mut [f64; 5],
    vy: &mut [f64; 5],
    vz: &mut [f64; 5],
    mass: &[f64; 5],
) {
    let dt = 0.01f64;
    for i in 0..5 {
        for j in (i + 1)..5 {
            let dx = x[i] - x[j];
            let dy = y[i] - y[j];
            let dz = z[i] - z[j];
            let d2 = dx * dx + dy * dy + dz * dz;
            let dist = d2.sqrt();
            let mag = dt / (d2 * dist);
            let mj = mass[j] * mag;
            let mi = mass[i] * mag;
            vx[i] -= dx * mj;
            vy[i] -= dy * mj;
            vz[i] -= dz * mj;
            vx[j] += dx * mi;
            vy[j] += dy * mi;
            vz[j] += dz * mi;
        }
    }
    for i in 0..5 {
        x[i] += dt * vx[i];
        y[i] += dt * vy[i];
        z[i] += dt * vz[i];
    }
}

fn clbg_nbody_energy(
    x: &[f64; 5],
    y: &[f64; 5],
    z: &[f64; 5],
    vx: &[f64; 5],
    vy: &[f64; 5],
    vz: &[f64; 5],
    mass: &[f64; 5],
) -> f64 {
    let mut e = 0.0f64;
    for i in 0..5 {
        e += 0.5 * mass[i] * (vx[i] * vx[i] + vy[i] * vy[i] + vz[i] * vz[i]);
        for j in (i + 1)..5 {
            let dx = x[i] - x[j];
            let dy = y[i] - y[j];
            let dz = z[i] - z[j];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            e -= (mass[i] * mass[j]) / dist;
        }
    }
    e
}

fn main() {
    let pi = 3.141592653589793f64;
    let solar_mass = 4.0 * pi * pi;
    let days_per_year = 365.24f64;
    let mut x = [
        0.0,
        4.84143144246472090,
        8.34336671824457987,
        12.8943695621391310,
        15.3796971148509165,
    ];
    let mut y = [
        0.0,
        -1.16032004402742839,
        4.12479856412430479,
        -15.1111514016986312,
        -25.9193146099879641,
    ];
    let mut z = [
        0.0,
        -0.103622044471123109,
        -0.403523417114321381,
        -0.223307578892655734,
        0.179258772950371181,
    ];
    let mut vx = [
        0.0,
        0.00166007664274403694 * days_per_year,
        -0.00276742510726862411 * days_per_year,
        0.00296460137564761618 * days_per_year,
        0.00268067772490389322 * days_per_year,
    ];
    let mut vy = [
        0.0,
        0.00769901118419740425 * days_per_year,
        0.00499852801234917238 * days_per_year,
        0.00237847173959480950 * days_per_year,
        0.00162824170038242295 * days_per_year,
    ];
    let mut vz = [
        0.0,
        -0.0000690460016972063023 * days_per_year,
        0.0000230417297573763929 * days_per_year,
        -0.0000296589568540237556 * days_per_year,
        -0.0000951592254519715870 * days_per_year,
    ];
    let mass = [
        solar_mass,
        0.000954791938424326609 * solar_mass,
        0.000285885980666130812 * solar_mass,
        0.0000436624404335156298 * solar_mass,
        0.0000515138902046611451 * solar_mass,
    ];

    let t0 = clbg_mono_ns();
    clbg_nbody_offset_momentum(&mut vx, &mut vy, &mut vz, &mass);
    for _ in 0..5000000 {
        clbg_nbody_advance(&mut x, &mut y, &mut z, &mut vx, &mut vy, &mut vz, &mass);
    }
    let e_after = clbg_nbody_energy(&x, &y, &z, &vx, &vy, &vz, &mass);
    let dt_ns = clbg_mono_ns().wrapping_sub(t0);
    let chk = ((-e_after) * 1000000000.0) as i64 as u64;
    println!("CHK={}\nNS_={}", chk, dt_ns);
}
