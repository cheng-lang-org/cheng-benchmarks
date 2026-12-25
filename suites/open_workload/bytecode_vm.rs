const FNV_OFFSET: u64 = 14695981039346656037;
const FNV_PRIME: u64 = 1099511628211;

const OP_HALT: u32 = 0;
const OP_LOAD_IMM: u32 = 1;
const OP_MOV: u32 = 2;
const OP_ADD: u32 = 3;
const OP_SUB: u32 = 4;
const OP_MUL: u32 = 5;
const OP_XOR: u32 = 6;
const OP_AND: u32 = 7;
const OP_SHL: u32 = 8;
const OP_SHR: u32 = 9;
const OP_CMP_LT: u32 = 10;
const OP_JMP: u32 = 11;
const OP_JZ: u32 = 12;
const OP_CALL: u32 = 13;
const OP_RET: u32 = 14;
const OP_LOAD_MEM: u32 = 15;
const OP_STORE_MEM: u32 = 16;
const OP_PUSH: u32 = 17;
const OP_POP: u32 = 18;
const OP_ADDI: u32 = 19;

#[inline(always)]
fn enc(op: u32, a: u32, b: u32, imm: i32) -> u64 {
    (op & 0xFF) as u64
        | (((a & 0xFF) as u64) << 8)
        | (((b & 0xFF) as u64) << 16)
        | (((imm as u32) as u64) << 24)
}

#[inline(always)]
fn fnv_mix(h: u64, v: u64) -> u64 {
    (h ^ v).wrapping_mul(FNV_PRIME)
}

fn build_program(code: &mut [u64; 64]) -> usize {
    let mut p = 0usize;
    let mut emit = |ins: u64| {
        code[p] = ins;
        p += 1;
    };
    emit(enc(OP_LOAD_IMM, 0, 0, 12345));
    emit(enc(OP_LOAD_IMM, 1, 0, 0));
    emit(enc(OP_LOAD_IMM, 2, 0, 8000));
    emit(enc(OP_CMP_LT, 6, 1, 2));
    emit(enc(OP_JZ, 6, 0, 20));
    emit(enc(OP_LOAD_IMM, 3, 0, 0));
    emit(enc(OP_LOAD_IMM, 4, 0, 25));
    emit(enc(OP_CMP_LT, 6, 3, 4));
    emit(enc(OP_JZ, 6, 0, 18));
    emit(enc(OP_ADD, 7, 1, 3));
    emit(enc(OP_CALL, 0, 0, 21));
    emit(enc(OP_LOAD_IMM, 4, 0, 255));
    emit(enc(OP_AND, 5, 7, 4));
    emit(enc(OP_LOAD_MEM, 4, 5, 0));
    emit(enc(OP_XOR, 0, 0, 4));
    emit(enc(OP_STORE_MEM, 5, 0, 0));
    emit(enc(OP_ADDI, 3, 0, 1));
    emit(enc(OP_JMP, 0, 0, 6));
    emit(enc(OP_ADDI, 1, 0, 1));
    emit(enc(OP_JMP, 0, 0, 3));
    emit(enc(OP_HALT, 0, 0, 0));
    emit(enc(OP_PUSH, 4, 0, 0));
    emit(enc(OP_PUSH, 5, 0, 0));
    emit(enc(OP_MOV, 4, 7, 0));
    emit(enc(OP_LOAD_IMM, 5, 0, 1664525));
    emit(enc(OP_MUL, 4, 4, 5));
    emit(enc(OP_ADDI, 4, 0, 1013904223));
    emit(enc(OP_SHR, 5, 4, 7));
    emit(enc(OP_XOR, 0, 0, 4));
    emit(enc(OP_ADD, 0, 0, 5));
    emit(enc(OP_AND, 5, 4, 5));
    emit(enc(OP_JZ, 5, 0, 33));
    emit(enc(OP_SHL, 0, 0, 1));
    emit(enc(OP_ADDI, 0, 0, 17));
    emit(enc(OP_POP, 5, 0, 0));
    emit(enc(OP_POP, 4, 0, 0));
    emit(enc(OP_RET, 0, 0, 0));
    p
}

fn main() {
    let mut code = [0u64; 64];
    let code_len = build_program(&mut code);
    let mut regs = [0u64; 8];
    let mut stack = [0u64; 64];
    let mut call_stack = [0i32; 32];
    let mut mem = [0u64; 256];
    for i in 0..256 {
        mem[i] = (i * 37 + 13) as u64;
    }

    let mut pc: i32 = 0;
    let mut sp: usize = 0;
    let mut csp: usize = 0;
    let mut ops: u64 = 0;
    let max_ops: u64 = 10_000_000;

    while pc >= 0 && (pc as usize) < code_len && ops < max_ops {
        let ins = code[pc as usize];
        pc += 1;
        let op = (ins & 0xFF) as u32;
        let a = ((ins >> 8) & 7) as usize;
        let b = ((ins >> 16) & 7) as usize;
        let imm = (ins >> 24) as u32 as i32;
        ops += 1;
        match op {
            OP_HALT => pc = -1,
            OP_LOAD_IMM => regs[a] = imm as i64 as u64,
            OP_MOV => regs[a] = regs[b],
            OP_ADD => regs[a] = regs[b].wrapping_add(regs[(imm & 7) as usize]),
            OP_SUB => regs[a] = regs[b].wrapping_sub(regs[(imm & 7) as usize]),
            OP_MUL => regs[a] = regs[b].wrapping_mul(regs[(imm & 7) as usize]),
            OP_XOR => regs[a] = regs[b] ^ regs[(imm & 7) as usize],
            OP_AND => regs[a] = regs[b] & regs[(imm & 7) as usize],
            OP_SHL => regs[a] = regs[b] << (imm & 63),
            OP_SHR => regs[a] = regs[b] >> (regs[(imm & 7) as usize] & 7),
            OP_CMP_LT => regs[a] = if regs[b] < regs[(imm & 7) as usize] { 1 } else { 0 },
            OP_JMP => pc = imm,
            OP_JZ => {
                if regs[a] == 0 {
                    pc = imm;
                }
            }
            OP_CALL => {
                if csp < 32 {
                    call_stack[csp] = pc;
                    csp += 1;
                    pc = imm;
                }
            }
            OP_RET => {
                if csp > 0 {
                    csp -= 1;
                    pc = call_stack[csp];
                } else {
                    pc = -1;
                }
            }
            OP_LOAD_MEM => regs[a] = mem[(regs[b] & 255) as usize],
            OP_STORE_MEM => mem[(regs[a] & 255) as usize] = regs[b],
            OP_PUSH => {
                if sp < 64 {
                    stack[sp] = regs[a];
                    sp += 1;
                }
            }
            OP_POP => {
                if sp > 0 {
                    sp -= 1;
                    regs[a] = stack[sp];
                }
            }
            OP_ADDI => regs[a] = regs[a].wrapping_add(imm as i64 as u64),
            _ => pc = -1,
        }
    }

    let mut chk = FNV_OFFSET;
    chk = fnv_mix(chk, ops);
    for r in regs {
        chk = fnv_mix(chk, r);
    }
    for m in mem {
        chk = fnv_mix(chk, m);
    }
    println!("CHECKSUM={:016x}", chk);
}
