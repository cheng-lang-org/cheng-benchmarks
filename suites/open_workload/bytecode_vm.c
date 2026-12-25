#include <stdint.h>
#include <stdio.h>

#define FNV_OFFSET 14695981039346656037ULL
#define FNV_PRIME  1099511628211ULL

enum {
    OP_HALT = 0,
    OP_LOAD_IMM = 1,
    OP_MOV = 2,
    OP_ADD = 3,
    OP_SUB = 4,
    OP_MUL = 5,
    OP_XOR = 6,
    OP_AND = 7,
    OP_SHL = 8,
    OP_SHR = 9,
    OP_CMP_LT = 10,
    OP_JMP = 11,
    OP_JZ = 12,
    OP_CALL = 13,
    OP_RET = 14,
    OP_LOAD_MEM = 15,
    OP_STORE_MEM = 16,
    OP_PUSH = 17,
    OP_POP = 18,
    OP_ADDI = 19,
};

// Instruction packing: op | (a << 8) | (b << 16) | (imm << 24)
static inline uint64_t enc(uint32_t op, uint32_t a, uint32_t b, int32_t imm) {
    return (uint64_t)(op & 0xFFu)
         | ((uint64_t)(a & 0xFFu) << 8)
         | ((uint64_t)(b & 0xFFu) << 16)
         | ((uint64_t)(uint32_t)imm << 24);
}

static inline uint64_t fnv_mix(uint64_t h, uint64_t v) {
    return (h ^ v) * FNV_PRIME;
}

static int32_t build_program(uint64_t *code) {
    int32_t p = 0;
    // Registers: r0=acc, r1=outer_i, r2=outer_n, r3=inner_j, r4=tmp, r5=idx, r6=cmp, r7=arg
    code[p++] = enc(OP_LOAD_IMM, 0, 0, 12345);    // 0: r0 = 12345
    code[p++] = enc(OP_LOAD_IMM, 1, 0, 0);        // 1: r1 = 0
    code[p++] = enc(OP_LOAD_IMM, 2, 0, 8000);     // 2: r2 = 8000
    // outer_loop @ 3:
    code[p++] = enc(OP_CMP_LT, 6, 1, 0);          // 3: r6 = (r1 < r2) -- b=2 below
    code[p - 1] = enc(OP_CMP_LT, 6, 1, 2);        // 3: cmp r1 < r2
    code[p++] = enc(OP_JZ, 6, 0, 20);             // 4: if r6==0 goto halt@20
    code[p++] = enc(OP_LOAD_IMM, 3, 0, 0);        // 5: r3 = 0
    // inner_loop @ 6:
    code[p++] = enc(OP_LOAD_IMM, 4, 0, 25);       // 6: r4 = 25
    code[p++] = enc(OP_CMP_LT, 6, 3, 4);          // 7: cmp r3 < r4
    code[p++] = enc(OP_JZ, 6, 0, 18);             // 8: if r6==0 goto outer_next@18
    code[p++] = enc(OP_ADD, 7, 1, 3);             // 9: r7 = r1 + r3
    code[p++] = enc(OP_CALL, 0, 0, 21);           // 10: call mix_fn@21
    code[p++] = enc(OP_AND, 5, 7, 0);             // 11: r5 = r7 (will mask below)
    code[p - 1] = enc(OP_LOAD_IMM, 4, 0, 255);    // 11: r4 = 255
    code[p++] = enc(OP_AND, 5, 7, 4);             // 12: r5 = r7 & r4
    code[p++] = enc(OP_LOAD_MEM, 4, 5, 0);        // 13: r4 = mem[r5]
    code[p++] = enc(OP_XOR, 0, 0, 4);             // 14: r0 ^= r4
    code[p++] = enc(OP_STORE_MEM, 5, 0, 0);       // 15: mem[r5] = r0
    code[p++] = enc(OP_ADDI, 3, 0, 1);            // 16: r3 += 1
    code[p++] = enc(OP_JMP, 0, 0, 6);             // 17: goto inner_loop@6
    // outer_next @ 18:
    code[p++] = enc(OP_ADDI, 1, 0, 1);            // 18: r1 += 1
    code[p++] = enc(OP_JMP, 0, 0, 3);             // 19: goto outer_loop@3
    // halt @ 20:
    code[p++] = enc(OP_HALT, 0, 0, 0);            // 20: halt
    // mix_fn @ 21: uses stack push/pop, shifts, mul, branch
    code[p++] = enc(OP_PUSH, 4, 0, 0);            // 21: push r4
    code[p++] = enc(OP_PUSH, 5, 0, 0);            // 22: push r5
    code[p++] = enc(OP_MOV, 4, 7, 0);             // 23: r4 = r7
    code[p++] = enc(OP_LOAD_IMM, 5, 0, 1664525);  // 24: r5 = 1664525
    code[p++] = enc(OP_MUL, 4, 4, 5);             // 25: r4 *= r5
    code[p++] = enc(OP_ADDI, 4, 0, 1013904223);   // 26: r4 += 1013904223
    code[p++] = enc(OP_SHR, 5, 4, 7);             // 27: r5 = r4 >> (r7 & 7) -- handled in op
    code[p++] = enc(OP_XOR, 0, 0, 4);             // 28: r0 ^= r4
    code[p++] = enc(OP_ADD, 0, 0, 5);             // 29: r0 += r5
    code[p++] = enc(OP_AND, 5, 4, 5);             // 30: r5 = r4 & r5
    code[p++] = enc(OP_JZ, 5, 0, 33);             // 31: if r5==0 goto skip@33
    code[p++] = enc(OP_SHL, 0, 0, 1);             // 32: r0 = r0 << 1
    // skip @ 33:
    code[p++] = enc(OP_ADDI, 0, 0, 17);           // 33: r0 += 17
    code[p++] = enc(OP_POP, 5, 0, 0);             // 34: pop r5
    code[p++] = enc(OP_POP, 4, 0, 0);             // 35: pop r4
    code[p++] = enc(OP_RET, 0, 0, 0);             // 36: ret
    return p;
}

int main(void) {
    uint64_t code[64];
    int32_t code_len = build_program(code);
    uint64_t regs[8] = {0};
    uint64_t stack[64] = {0};
    int32_t call_stack[32] = {0};
    uint64_t mem[256];
    for (int32_t i = 0; i < 256; i++) {
        mem[i] = (uint64_t)(i * 37 + 13);
    }

    int32_t pc = 0;
    int32_t sp = 0;
    int32_t csp = 0;
    uint64_t ops = 0;
    const uint64_t max_ops = 10000000ULL;

    while (pc >= 0 && pc < code_len && ops < max_ops) {
        uint64_t ins = code[pc++];
        uint32_t op = (uint32_t)(ins & 0xFFu);
        uint32_t a = (uint32_t)((ins >> 8) & 7u);
        uint32_t b = (uint32_t)((ins >> 16) & 7u);
        int32_t imm = (int32_t)(uint32_t)(ins >> 24);
        ops++;
        switch (op) {
            case OP_HALT:
                pc = -1;
                break;
            case OP_LOAD_IMM:
                regs[a] = (uint64_t)(int64_t)imm;
                break;
            case OP_MOV:
                regs[a] = regs[b];
                break;
            case OP_ADD:
                regs[a] = regs[b] + regs[imm & 7];
                break;
            case OP_SUB:
                regs[a] = regs[b] - regs[imm & 7];
                break;
            case OP_MUL:
                regs[a] = regs[b] * regs[imm & 7];
                break;
            case OP_XOR:
                regs[a] = regs[b] ^ regs[imm & 7];
                break;
            case OP_AND:
                regs[a] = regs[b] & regs[imm & 7];
                break;
            case OP_SHL:
                regs[a] = regs[b] << (uint64_t)(imm & 63);
                break;
            case OP_SHR:
                regs[a] = regs[b] >> (regs[imm & 7] & 7u);
                break;
            case OP_CMP_LT:
                regs[a] = (regs[b] < regs[imm & 7]) ? 1ULL : 0ULL;
                break;
            case OP_JMP:
                pc = imm;
                break;
            case OP_JZ:
                if (regs[a] == 0ULL) pc = imm;
                break;
            case OP_CALL:
                if (csp < 32) {
                    call_stack[csp++] = pc;
                    pc = imm;
                }
                break;
            case OP_RET:
                if (csp > 0) {
                    pc = call_stack[--csp];
                } else {
                    pc = -1;
                }
                break;
            case OP_LOAD_MEM:
                regs[a] = mem[regs[b] & 255u];
                break;
            case OP_STORE_MEM:
                mem[regs[a] & 255u] = regs[b];
                break;
            case OP_PUSH:
                if (sp < 64) stack[sp++] = regs[a];
                break;
            case OP_POP:
                if (sp > 0) regs[a] = stack[--sp];
                break;
            case OP_ADDI:
                regs[a] = regs[a] + (uint64_t)(int64_t)imm;
                break;
            default:
                pc = -1;
                break;
        }
    }

    uint64_t chk = FNV_OFFSET;
    chk = fnv_mix(chk, ops);
    for (int32_t i = 0; i < 8; i++) chk = fnv_mix(chk, regs[i]);
    for (int32_t i = 0; i < 256; i++) chk = fnv_mix(chk, mem[i]);
    printf("CHECKSUM=%016llx\n", (unsigned long long)chk);
    return 0;
}
