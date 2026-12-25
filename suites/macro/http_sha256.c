#include <stdbool.h>
#include <stdint.h>
#include <stdio.h>
#include <time.h>

static uint64_t mbh_mono_ns(void) {
    struct timespec ts;
    clock_gettime(CLOCK_MONOTONIC, &ts);
    return (uint64_t)ts.tv_sec * 1000000000ULL + (uint64_t)ts.tv_nsec;
}

typedef struct {
    int32_t method_code;
    int32_t path_off;
    int32_t path_len;
    int32_t header_count;
    int32_t content_length;
    uint64_t host_hash;
    uint64_t auth_hash;
    uint64_t header_hash;
    int32_t body_off;
    int32_t body_len;
    bool keep_alive;
    bool valid;
} HttpReq;

typedef struct {
    uint32_t state[8];
    uint8_t blk[64];
    int32_t blk_len;
    uint64_t total_len;
    uint32_t k[64];
} Sha256Ctx;

static inline void mbh_emit_b(uint8_t buf[2048], int32_t *pos, int32_t b) {
    if (*pos < 2048) {
        buf[*pos] = (uint8_t)(b & 255);
        (*pos)++;
    }
}

static inline void mbh_emit_4(uint8_t buf[2048], int32_t *pos, int32_t a, int32_t b, int32_t c, int32_t d) {
    mbh_emit_b(buf, pos, a);
    mbh_emit_b(buf, pos, b);
    mbh_emit_b(buf, pos, c);
    mbh_emit_b(buf, pos, d);
}

static void mbh_emit_dec(uint8_t buf[2048], int32_t *pos, int32_t v) {
    uint8_t digits[16];
    int32_t n = 0;
    int32_t cur = v;
    if (cur == 0) {
        mbh_emit_b(buf, pos, 48);
        return;
    }
    while (cur > 0 && n < 16) {
        int32_t q = cur / 10;
        int32_t r = cur - q * 10;
        digits[n++] = (uint8_t)(48 + r);
        cur = q;
    }
    for (int32_t i = n - 1; i >= 0; i--) {
        mbh_emit_b(buf, pos, (int32_t)digits[i]);
    }
}

static int32_t mbh_build_request(uint8_t buf[2048], uint32_t seed) {
    int32_t p = 0;
    uint32_t s = seed;
    int32_t m = (int32_t)(s & 3U);
    if (m == 0) mbh_emit_4(buf, &p, 71, 69, 84, 32);
    else if (m == 1) { mbh_emit_4(buf, &p, 80, 79, 83, 84); mbh_emit_b(buf, &p, 32); }
    else if (m == 2) mbh_emit_4(buf, &p, 80, 85, 84, 32);
    else { mbh_emit_4(buf, &p, 68, 69, 76, 69); mbh_emit_b(buf, &p, 84); mbh_emit_b(buf, &p, 69); mbh_emit_b(buf, &p, 32); }
    mbh_emit_4(buf, &p, 47, 97, 112, 105);
    mbh_emit_4(buf, &p, 47, 118, 50, 47);
    mbh_emit_4(buf, &p, 105, 116, 101, 109);
    mbh_emit_b(buf, &p, 47);
    s = s * 1664525U + 1013904223U;
    mbh_emit_dec(buf, &p, (int32_t)((s >> 16) & 4095U));
    mbh_emit_4(buf, &p, 63, 114, 61, 48 + (int32_t)(s & 7U));
    mbh_emit_4(buf, &p, 32, 72, 84, 84);
    mbh_emit_4(buf, &p, 80, 47, 49, 46);
    mbh_emit_b(buf, &p, 49);
    mbh_emit_b(buf, &p, 13);
    mbh_emit_b(buf, &p, 10);
    mbh_emit_4(buf, &p, 72, 111, 115, 116);
    mbh_emit_4(buf, &p, 58, 32, 101, 100);
    mbh_emit_4(buf, &p, 103, 101, 45, 48 + (int32_t)((s >> 8) & 7U));
    mbh_emit_4(buf, &p, 46, 110, 101, 116);
    mbh_emit_b(buf, &p, 13);
    mbh_emit_b(buf, &p, 10);
    mbh_emit_4(buf, &p, 65, 117, 116, 104);
    mbh_emit_4(buf, &p, 111, 114, 105, 122);
    mbh_emit_4(buf, &p, 97, 116, 105, 111);
    mbh_emit_4(buf, &p, 110, 58, 32, 66);
    mbh_emit_4(buf, &p, 101, 97, 114, 101);
    mbh_emit_4(buf, &p, 114, 32, 116, 111);
    mbh_emit_b(buf, &p, 107);
    mbh_emit_b(buf, &p, 95);
    mbh_emit_dec(buf, &p, (int32_t)(s & 65535U));
    mbh_emit_b(buf, &p, 13);
    mbh_emit_b(buf, &p, 10);
    mbh_emit_4(buf, &p, 67, 111, 110, 110);
    mbh_emit_4(buf, &p, 101, 99, 116, 105);
    mbh_emit_4(buf, &p, 111, 110, 58, 32);
    if ((s & 16U) == 0U) {
        mbh_emit_4(buf, &p, 107, 101, 101, 112);
        mbh_emit_4(buf, &p, 45, 97, 108, 105);
        mbh_emit_b(buf, &p, 118);
        mbh_emit_b(buf, &p, 101);
    } else {
        mbh_emit_4(buf, &p, 99, 108, 111, 115);
        mbh_emit_b(buf, &p, 101);
    }
    mbh_emit_b(buf, &p, 13);
    mbh_emit_b(buf, &p, 10);
    s = s * 1664525U + 1013904223U;
    int32_t body_len = 256 + (int32_t)((s >> 20) & 511U);
    mbh_emit_4(buf, &p, 67, 111, 110, 116);
    mbh_emit_4(buf, &p, 101, 110, 116, 45);
    mbh_emit_4(buf, &p, 76, 101, 110, 103);
    mbh_emit_4(buf, &p, 116, 104, 58, 32);
    mbh_emit_dec(buf, &p, body_len);
    mbh_emit_b(buf, &p, 13);
    mbh_emit_b(buf, &p, 10);
    mbh_emit_b(buf, &p, 13);
    mbh_emit_b(buf, &p, 10);
    for (int32_t i = 0; i < body_len; i++) {
        s = s * 1664525U + 1013904223U;
        mbh_emit_b(buf, &p, (int32_t)((s >> 24) & 255U));
    }
    return p;
}

static inline int32_t mbh_to_lower(int32_t c) {
    if (c >= 65 && c <= 90) return c + 32;
    return c;
}

static uint64_t mbh_hash_range_ci(const uint8_t buf[2048], int32_t off, int32_t n) {
    uint64_t h = 2166136261ULL;
    for (int32_t i = 0; i < n; i++) {
        h = (h ^ (uint64_t)mbh_to_lower((int32_t)buf[off + i])) * 16777619ULL;
    }
    return h;
}

static uint64_t mbh_hash_range(const uint8_t buf[2048], int32_t off, int32_t n) {
    uint64_t h = 2166136261ULL;
    for (int32_t i = 0; i < n; i++) {
        h = (h ^ (uint64_t)buf[off + i]) * 16777619ULL;
    }
    return h;
}

static void mbh_parse_http(const uint8_t buf[2048], int32_t n, HttpReq *req) {
    req->method_code = 0;
    req->path_off = 0;
    req->path_len = 0;
    req->header_count = 0;
    req->content_length = 0;
    req->host_hash = 0;
    req->auth_hash = 0;
    req->header_hash = 14695981039346656037ULL;
    req->body_off = 0;
    req->body_len = 0;
    req->keep_alive = false;
    req->valid = false;
    int32_t pos = 0;
    int32_t m_start = pos;
    while (pos < n && (int32_t)buf[pos] != 32) pos++;
    int32_t m_len = pos - m_start;
    if (m_len == 3 && (int32_t)buf[m_start] == 71) req->method_code = 1;
    else if (m_len == 4 && (int32_t)buf[m_start] == 80) req->method_code = 2;
    else if (m_len == 3 && (int32_t)buf[m_start] == 80) req->method_code = 3;
    else if (m_len == 6 && (int32_t)buf[m_start] == 68) req->method_code = 4;
    if (pos >= n) return;
    pos++;
    req->path_off = pos;
    while (pos < n && (int32_t)buf[pos] != 32) pos++;
    req->path_len = pos - req->path_off;
    while (pos < n && (int32_t)buf[pos] != 10) pos++;
    if (pos < n) pos++;
    while (pos < n) {
        if (pos + 1 < n && (int32_t)buf[pos] == 13 && (int32_t)buf[pos + 1] == 10) {
            pos += 2;
            break;
        }
        int32_t k_off = pos;
        while (pos < n && (int32_t)buf[pos] != 58 && (int32_t)buf[pos] != 13) pos++;
        int32_t k_len = pos - k_off;
        if (pos < n && (int32_t)buf[pos] == 58) pos++;
        while (pos < n && ((int32_t)buf[pos] == 32 || (int32_t)buf[pos] == 9)) pos++;
        int32_t v_off = pos;
        while (pos < n && (int32_t)buf[pos] != 13 && (int32_t)buf[pos] != 10) pos++;
        int32_t v_len = pos - v_off;
        if (pos + 1 < n && (int32_t)buf[pos] == 13 && (int32_t)buf[pos + 1] == 10) pos += 2;
        else if (pos < n && (int32_t)buf[pos] == 10) pos++;
        uint64_t kh = mbh_hash_range_ci(buf, k_off, k_len);
        uint64_t vh = mbh_hash_range(buf, v_off, v_len);
        req->header_count++;
        req->header_hash = (req->header_hash ^ kh ^ vh) * 1099511628211ULL;
        if (k_len == 4 && mbh_to_lower((int32_t)buf[k_off]) == 104) req->host_hash = vh;
        else if (k_len == 13 && mbh_to_lower((int32_t)buf[k_off]) == 97) req->auth_hash = vh;
        else if (k_len == 10 && mbh_to_lower((int32_t)buf[k_off]) == 99) {
            if (v_len >= 4 && mbh_to_lower((int32_t)buf[v_off]) == 107) req->keep_alive = true;
        } else if (k_len == 14 && mbh_to_lower((int32_t)buf[k_off]) == 99) {
            int32_t cl = 0;
            for (int32_t j = 0; j < v_len; j++) {
                int32_t d = (int32_t)buf[v_off + j];
                if (d >= 48 && d <= 57) cl = cl * 10 + (d - 48);
            }
            req->content_length = cl;
        }
    }
    req->body_off = pos;
    if (pos + req->content_length <= n) {
        req->body_len = req->content_length;
        req->valid = true;
    }
}

static inline uint32_t mbh_rotr32(uint32_t x, uint32_t n) {
    return (x >> n) | (x << (32U - n));
}

static void mbh_sha256_init_k(Sha256Ctx *ctx) {
    static const uint32_t ks[64] = {
        0x428a2f98U, 0x71374491U, 0xb5c0fbcfU, 0xe9b5dba5U, 0x3956c25bU, 0x59f111f1U, 0x923f82a4U, 0xab1c5ed5U,
        0xd807aa98U, 0x12835b01U, 0x243185beU, 0x550c7dc3U, 0x72be5d74U, 0x80deb1feU, 0x9bdc06a7U, 0xc19bf174U,
        0xe49b69c1U, 0xefbe4786U, 0x0fc19dc6U, 0x240ca1ccU, 0x2de92c6fU, 0x4a7484aaU, 0x5cb0a9dcU, 0x76f988daU,
        0x983e5152U, 0xa831c66dU, 0xb00327c8U, 0xbf597fc7U, 0xc6e00bf3U, 0xd5a79147U, 0x06ca6351U, 0x14292967U,
        0x27b70a85U, 0x2e1b2138U, 0x4d2c6dfcU, 0x53380d13U, 0x650a7354U, 0x766a0abbU, 0x81c2c92eU, 0x92722c85U,
        0xa2bfe8a1U, 0xa81a664bU, 0xc24b8b70U, 0xc76c51a3U, 0xd192e819U, 0xd6990624U, 0xf40e3585U, 0x106aa070U,
        0x19a4c116U, 0x1e376c08U, 0x2748774cU, 0x34b0bcb5U, 0x391c0cb3U, 0x4ed8aa4aU, 0x5b9cca4fU, 0x682e6ff3U,
        0x748f82eeU, 0x78a5636fU, 0x84c87814U, 0x8cc70208U, 0x90befffaU, 0xa4506cebU, 0xbef9a3f7U, 0xc67178f2U
    };
    for (int32_t i = 0; i < 64; i++) ctx->k[i] = ks[i];
}

static void mbh_sha256_reset(Sha256Ctx *ctx) {
    ctx->state[0] = 0x6a09e667U;
    ctx->state[1] = 0xbb67ae85U;
    ctx->state[2] = 0x3c6ef372U;
    ctx->state[3] = 0xa54ff53aU;
    ctx->state[4] = 0x510e527fU;
    ctx->state[5] = 0x9b05688cU;
    ctx->state[6] = 0x1f83d9abU;
    ctx->state[7] = 0x5be0cd19U;
    ctx->blk_len = 0;
    ctx->total_len = 0;
}

static void mbh_sha256_compress(Sha256Ctx *ctx) {
    uint32_t w[64];
    for (int32_t i = 0; i < 16; i++) {
        int32_t j = i * 4;
        w[i] = ((uint32_t)ctx->blk[j] << 24) | ((uint32_t)ctx->blk[j + 1] << 16) |
               ((uint32_t)ctx->blk[j + 2] << 8) | (uint32_t)ctx->blk[j + 3];
    }
    for (int32_t i = 16; i < 64; i++) {
        uint32_t s0 = mbh_rotr32(w[i - 15], 7) ^ mbh_rotr32(w[i - 15], 18) ^ (w[i - 15] >> 3);
        uint32_t s1 = mbh_rotr32(w[i - 2], 17) ^ mbh_rotr32(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    uint32_t a = ctx->state[0], b = ctx->state[1], c = ctx->state[2], d = ctx->state[3];
    uint32_t e = ctx->state[4], f = ctx->state[5], g = ctx->state[6], h = ctx->state[7];
    for (int32_t i = 0; i < 64; i++) {
        uint32_t s1 = mbh_rotr32(e, 6) ^ mbh_rotr32(e, 11) ^ mbh_rotr32(e, 25);
        uint32_t ch = (e & f) ^ ((~e) & g);
        uint32_t temp1 = h + s1 + ch + ctx->k[i] + w[i];
        uint32_t s0 = mbh_rotr32(a, 2) ^ mbh_rotr32(a, 13) ^ mbh_rotr32(a, 22);
        uint32_t maj = (a & b) ^ (a & c) ^ (b & c);
        uint32_t temp2 = s0 + maj;
        h = g; g = f; f = e; e = d + temp1;
        d = c; c = b; b = a; a = temp1 + temp2;
    }
    ctx->state[0] += a; ctx->state[1] += b; ctx->state[2] += c; ctx->state[3] += d;
    ctx->state[4] += e; ctx->state[5] += f; ctx->state[6] += g; ctx->state[7] += h;
}

static inline void mbh_sha256_update_byte(Sha256Ctx *ctx, uint8_t b) {
    ctx->blk[ctx->blk_len++] = b;
    ctx->total_len++;
    if (ctx->blk_len == 64) {
        mbh_sha256_compress(ctx);
        ctx->blk_len = 0;
    }
}

static void mbh_sha256_update_range(Sha256Ctx *ctx, const uint8_t buf[2048], int32_t off, int32_t n) {
    for (int32_t i = 0; i < n; i++) mbh_sha256_update_byte(ctx, buf[off + i]);
}

static uint64_t mbh_sha256_final(Sha256Ctx *ctx) {
    uint64_t total_bits = ctx->total_len * 8ULL;
    mbh_sha256_update_byte(ctx, 0x80U);
    while (ctx->blk_len != 56) mbh_sha256_update_byte(ctx, 0);
    for (int32_t i = 0; i < 8; i++) {
        uint64_t shift = (uint64_t)((7 - i) * 8);
        ctx->blk[56 + i] = (uint8_t)((total_bits >> shift) & 255ULL);
    }
    mbh_sha256_compress(ctx);
    uint64_t lo = ((uint64_t)ctx->state[0] << 32) | (uint64_t)ctx->state[1];
    uint64_t hi = ((uint64_t)ctx->state[6] << 32) | (uint64_t)ctx->state[7];
    return lo ^ (hi * 1099511628211ULL);
}

int main(void) {
    uint8_t buf[2048];
    HttpReq req;
    Sha256Ctx ctx;
    mbh_sha256_init_k(&ctx);
    const int32_t iters = 2000;
    uint64_t chk = 0;
    uint64_t t0 = mbh_mono_ns();
    for (int32_t it = 0; it < iters; it++) {
        int32_t n = mbh_build_request(buf, 0x2468ACE1U + (uint32_t)(it * 65537));
        mbh_parse_http(buf, n, &req);
        mbh_sha256_reset(&ctx);
        mbh_sha256_update_byte(&ctx, (uint8_t)req.method_code);
        mbh_sha256_update_range(&ctx, buf, req.path_off, req.path_len);
        mbh_sha256_update_range(&ctx, buf, req.body_off, req.body_len);
        uint64_t dig = mbh_sha256_final(&ctx);
        uint64_t ka = req.keep_alive ? 1ULL : 0ULL;
        chk ^= dig ^ req.host_hash ^ req.auth_hash ^ req.header_hash ^ (ka << 3) ^ (uint64_t)req.header_count;
    }
    uint64_t dt = mbh_mono_ns() - t0;
    printf("CHK=%llu\nNS_=%llu\n", (unsigned long long)chk, (unsigned long long)dt);
    return 0;
}
