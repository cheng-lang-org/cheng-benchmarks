#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint8_t fasta_buf[2500000];

static uint64_t nlb_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

__attribute__((noinline))
static void clbg_fasta_fill_random(int start_pos, int count, int *seed, const uint8_t chars[16], const double probs[16], int tbl_len) {
    const int im = 139968;
    const int ia = 3877;
    const int ic = 29573;
    const double inv_im = 1.0 / 139968.0;
    int s = *seed;
    for (int i = 0; i < count; i++) {
        s = (s * ia + ic) % im;
        double r = (double)s * inv_im;
        int j = 0;
        while (j < tbl_len - 1) {
            if (r < probs[j]) break;
            j++;
        }
        fasta_buf[start_pos + i] = chars[j];
    }
    *seed = s;
}

__attribute__((noinline))
static uint64_t clbg_fasta_run(void) {
    const char *alu_str = "GGCCGGGCGCGGTGGCTCACGCCTGTAATCCCAGCACTTTGGGAGGCCGAGGCGGGCGGATCACCTGAGGTCAGGAGTTCGAGACCAGCCTGGCCAACATGGTGAAACCCCGTCTCTACTAAAAATACAAAAATTAGCCGGGCGTGGTGGCGCGCGCCTGTAATCCCAGCTACTCGGGAGGCTGAGGCAGGAGAATCGCTTGAACCCGGGAGGCGGAGGTTGCAGTGAGCCGAGATCGCGCCACTGCACTCCAGCCTGGGCGACAGAGCGAGACTCCGTCTCAAAAA";
    const int alu_len = 287;
    int pos = 0;
    const int n1 = 500000;
    int ai = 0;
    for (int i = 0; i < n1; i++) {
        fasta_buf[pos++] = (uint8_t)alu_str[ai];
        ai++;
        if (ai >= alu_len) ai = 0;
    }

    uint8_t iub_chars[16] = {'a','c','g','t','B','D','H','K','M','N','R','S','V','W','Y',0};
    double iub_probs[16] = {0.27,0.39,0.51,0.78,0.80,0.82,0.84,0.86,0.88,0.90,0.92,0.94,0.96,0.98,1.00,1.00};

    uint8_t hs_chars[16] = {'a','c','g','t',0};
    double hs_probs[16] = {0.3029549426680, 0.5009432431601, 0.6984905497992, 1.0000000000000};

    int seed = 42;
    const int n2 = 1000000;
    clbg_fasta_fill_random(pos, n2, &seed, iub_chars, iub_probs, 15);
    pos += n2;
    const int n3 = 1000000;
    clbg_fasta_fill_random(pos, n3, &seed, hs_chars, hs_probs, 4);
    pos += n3;

    uint8_t comp[256];
    for (int ci = 0; ci < 256; ci++) comp[ci] = (uint8_t)ci;
    comp['A'] = 'T'; comp['a'] = 'T';
    comp['T'] = 'A'; comp['t'] = 'A';
    comp['U'] = 'A'; comp['u'] = 'A';
    comp['C'] = 'G'; comp['c'] = 'G';
    comp['G'] = 'C'; comp['g'] = 'C';
    comp['M'] = 'K'; comp['m'] = 'K';
    comp['K'] = 'M'; comp['k'] = 'M';
    comp['R'] = 'Y'; comp['r'] = 'Y';
    comp['Y'] = 'R'; comp['y'] = 'R';
    comp['W'] = 'W'; comp['w'] = 'W';
    comp['S'] = 'S'; comp['s'] = 'S';
    comp['V'] = 'B'; comp['v'] = 'B';
    comp['B'] = 'V'; comp['b'] = 'V';
    comp['H'] = 'D'; comp['h'] = 'D';
    comp['D'] = 'H'; comp['d'] = 'H';
    comp['N'] = 'N'; comp['n'] = 'N';

    int lo = 0;
    int hi = pos - 1;
    while (lo < hi) {
        uint8_t ca = comp[fasta_buf[lo]];
        uint8_t cb = comp[fasta_buf[hi]];
        fasta_buf[lo] = cb;
        fasta_buf[hi] = ca;
        lo++;
        hi--;
    }
    if (lo == hi) {
        fasta_buf[lo] = comp[fasta_buf[lo]];
    }

    uint64_t h = 0xCBF29CE484222325ULL;
    const uint64_t prime = 0x100000001B3ULL;
    for (int i = 0; i < pos; i++) {
        h = (h ^ (uint64_t)fasta_buf[i]) * prime;
    }
    return h;
}

int main(void) {
    uint64_t t0 = nlb_mono_ns();
    uint64_t chk = clbg_fasta_run();
    uint64_t dt = nlb_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
