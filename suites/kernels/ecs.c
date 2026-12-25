#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

typedef struct {
    int64_t px;
    int64_t py;
    int64_t vx;
    int64_t vy;
    int32_t mass;
    int32_t flags;
} NlbEntity;

__attribute__((noinline))
static void nlb_q7x_ecs_tick(NlbEntity *e, int64_t drag) {
    if ((e->flags & 1) == 0) return;
    e->px += e->vx;
    e->py += e->vy;
    if (e->px > 100000LL || e->px < -100000LL) e->vx = -e->vx;
    if (e->py > 100000LL || e->py < -100000LL) e->vy = -e->vy;
    e->vx = e->vx - (e->vx / drag) + (int64_t)(e->mass & 3);
    e->vy = e->vy - (e->vy / drag) - (int64_t)((e->mass >> 2) & 3);
}

static uint64_t nlb_q7x_ecs_hash(NlbEntity e) {
    return (uint64_t)(e.px * 1315423911LL) ^ (uint64_t)(e.py * 2654435761LL) ^ (uint64_t)(e.vx + e.vy);
}

int main(void) {
    NlbEntity ents[512];
    for (int i = 0; i < 512; i++) {
        ents[i].px = (int64_t)(i * 17);
        ents[i].py = (int64_t)(i * 31 - 4000);
        ents[i].vx = (int64_t)((i & 15) - 7);
        ents[i].vy = (int64_t)(((i >> 4) & 15) - 8);
        ents[i].mass = (i & 31) + 1;
        ents[i].flags = 1 + (i & 3);
    }
    const int ticks = 2000;
    uint64_t t0 = nlb_mono_ns();
    for (int t = 0; t < ticks; t++) {
        int64_t drag = (int64_t)(16 + (t & 7));
        for (int i = 0; i < 512; i++) {
            nlb_q7x_ecs_tick(&ents[i], drag);
        }
    }
    uint64_t dt = nlb_mono_ns() - t0;
    uint64_t chk = 0;
    for (int i = 0; i < 512; i++) {
        chk ^= nlb_q7x_ecs_hash(ents[i]);
    }
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
