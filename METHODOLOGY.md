# Benchmark Methodology

This repository exists to make every source file, compiler flag, checksum, and regression behind [cheng-lang.org/performance/](https://cheng-lang.org/performance/) publicly inspectable.

## Transparency Boundary

- The Cheng compiler and all active production libraries are currently maintained inside the **private** `cheng-lang` monorepo.
- The active public repository under [github.com/cheng-lang-org](https://github.com/cheng-lang-org) is this repository (`cheng-benchmarks`), including Issues and Discussions. Earlier standalone repos under the org are historical snapshots and are not active libraries.
- Zero-install browser demos: [cheng-lang.org/browser/](https://cheng-lang.org/browser/) and [cheng-lang.org/code/](https://cheng-lang.org/code/).

## Reference Snapshot (`results/bake_v46f_2026-12-25.json`)

- **Date**: `2026-12-25`
- **Compiler**: Self-Hosted Fixed-Point Compiler (`Bake v46f`, commit `71ff5850d`, driver SHA-256 prefix `a57813150587`, linker `20060b327a43`, `cheng_win64_emu` `fcf42b8e3bcb`)
- **Hardware**: Apple M4 Pro (14 cores, macOS 27.3) and AMD EPYC-Rome (Linux x86_64)
- **Baselines**: Apple clang `21.0.0` (`-O3 -mcpu=native` / `-march=native`, `-lm` for CLBG), rustc `1.99.1` (`-C opt-level=3 -C lto=fat -C codegen-units=1 -C target-cpu=native -C panic=abort`), Node.js `v24.14.0`
- **Protocol**: Interleaved execution (`C -> Rust -> Cheng`) with mandatory output checksum (`CHK=` / `CHECKSUM=`) parity across all three languages.

## Why No Python?

All runner scripts here use only POSIX `bash`, `awk`, and `node` (`node:fs`, `node:child_process`) so contributors can audit and run everything without installing Python environments.

## Running Locally

```bash
# Quick check (1 iteration, verifies C & Rust compile, run, and match Bake v46f checksums)
bash scripts/run_benchmarks.sh --suite all --iters 1

# Single suite with 15 interleaved rounds
bash scripts/run_benchmarks.sh --suite clbg --iters 15 --out-json /tmp/clbg.json

# WASM32 Node.js verification (with wasm-ld & rustc wasm32-unknown-unknown)
node suites/wasm32/run_wasm.mjs <rust.wasm> <c.wasm> 7 [cheng.wasm]
```
