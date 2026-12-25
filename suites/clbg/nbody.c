#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t clbg_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

static void clbg_nbody_offset_momentum(double vx[5], double vy[5], double vz[5], const double mass[5]) {
    double px = 0.0, py = 0.0, pz = 0.0;
    for (int i = 0; i < 5; i++) {
        px += vx[i] * mass[i];
        py += vy[i] * mass[i];
        pz += vz[i] * mass[i];
    }
    const double solar_mass = 4.0 * 3.141592653589793 * 3.141592653589793;
    vx[0] = -px / solar_mass;
    vy[0] = -py / solar_mass;
    vz[0] = -pz / solar_mass;
}

__attribute__((noinline))
static void clbg_nbody_advance(double x[5], double y[5], double z[5], double vx[5], double vy[5], double vz[5], const double mass[5]) {
    const double dt = 0.01;
    for (int i = 0; i < 5; i++) {
        for (int j = i + 1; j < 5; j++) {
            double dx = x[i] - x[j];
            double dy = y[i] - y[j];
            double dz = z[i] - z[j];
            double d2 = dx * dx + dy * dy + dz * dz;
            double dist = sqrt(d2);
            double mag = dt / (d2 * dist);
            double mj = mass[j] * mag;
            double mi = mass[i] * mag;
            vx[i] -= dx * mj;
            vy[i] -= dy * mj;
            vz[i] -= dz * mj;
            vx[j] += dx * mi;
            vy[j] += dy * mi;
            vz[j] += dz * mi;
        }
    }
    for (int i = 0; i < 5; i++) {
        x[i] += dt * vx[i];
        y[i] += dt * vy[i];
        z[i] += dt * vz[i];
    }
}

static double clbg_nbody_energy(const double x[5], const double y[5], const double z[5], const double vx[5], const double vy[5], const double vz[5], const double mass[5]) {
    double e = 0.0;
    for (int i = 0; i < 5; i++) {
        e += 0.5 * mass[i] * (vx[i] * vx[i] + vy[i] * vy[i] + vz[i] * vz[i]);
        for (int j = i + 1; j < 5; j++) {
            double dx = x[i] - x[j];
            double dy = y[i] - y[j];
            double dz = z[i] - z[j];
            double dist = sqrt(dx * dx + dy * dy + dz * dz);
            e -= (mass[i] * mass[j]) / dist;
        }
    }
    return e;
}

int main(void) {
    const double pi = 3.141592653589793;
    const double solar_mass = 4.0 * pi * pi;
    const double days_per_year = 365.24;
    double x[5] = {
        0.0,
        4.84143144246472090,
        8.34336671824457987,
        12.8943695621391310,
        15.3796971148509165
    };
    double y[5] = {
        0.0,
        -1.16032004402742839,
        4.12479856412430479,
        -15.1111514016986312,
        -25.9193146099879641
    };
    double z[5] = {
        0.0,
        -0.103622044471123109,
        -0.403523417114321381,
        -0.223307578892655734,
        0.179258772950371181
    };
    double vx[5] = {
        0.0,
        0.00166007664274403694 * days_per_year,
        -0.00276742510726862411 * days_per_year,
        0.00296460137564761618 * days_per_year,
        0.00268067772490389322 * days_per_year
    };
    double vy[5] = {
        0.0,
        0.00769901118419740425 * days_per_year,
        0.00499852801234917238 * days_per_year,
        0.00237847173959480950 * days_per_year,
        0.00162824170038242295 * days_per_year
    };
    double vz[5] = {
        0.0,
        -0.0000690460016972063023 * days_per_year,
        0.0000230417297573763929 * days_per_year,
        -0.0000296589568540237556 * days_per_year,
        -0.0000951592254519715870 * days_per_year
    };
    double mass[5] = {
        solar_mass,
        0.000954791938424326609 * solar_mass,
        0.000285885980666130812 * solar_mass,
        0.0000436624404335156298 * solar_mass,
        0.0000515138902046611451 * solar_mass
    };

    uint64_t t0 = clbg_mono_ns();
    clbg_nbody_offset_momentum(vx, vy, vz, mass);
    for (int step = 0; step < 5000000; step++) {
        clbg_nbody_advance(x, y, z, vx, vy, vz, mass);
    }
    double e_after = clbg_nbody_energy(x, y, z, vx, vy, vz, mass);
    uint64_t dt_ns = clbg_mono_ns() - t0;
    uint64_t chk = (uint64_t)(int64_t)((-e_after) * 1000000000.0);
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt_ns);
    return 0;
}
