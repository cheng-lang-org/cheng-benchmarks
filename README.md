# cheng-benchmarks

Public, reproducible benchmark sources and raw reference data backing [cheng-lang.org/performance/](https://cheng-lang.org/performance/) — **including known regressions**.

[中文说明 (README.zh-CN.md)](README.zh-CN.md) · [Methodology](METHODOLOGY.md) · [Raw Bake v46f JSON](results/bake_v46f_2026-12-25.json)

## Openness Note

The main Cheng compiler repository is currently **private**, so we do **not** label the compiler as fully open source. What **is** public today under [github.com/cheng-lang-org](https://github.com/cheng-lang-org):

- All **81 benchmark source files** (27 workloads × C / Rust / Cheng) + WASM32 kernels in this repository (`cheng-benchmarks`)
- Four production infrastructure repos: [`cheng-libp2p`](https://github.com/cheng-lang-org/cheng-libp2p), [`cheng-quic`](https://github.com/cheng-lang-org/cheng-quic), [`cheng-pebble`](https://github.com/cheng-lang-org/cheng-pebble), [`cheng-fusion`](https://github.com/cheng-lang-org/cheng-fusion)
- Zero-install WASM32 browser demos: [cheng-lang.org/browser/](https://cheng-lang.org/browser/) and [cheng-lang.org/code/](https://cheng-lang.org/code/)

## Suite Inventory (81 Source Files + WASM32)

| Directory | Workloads | Languages | Count |
| --- | --- | --- | --- |
| `suites/clbg/` | `nbody`, `spectral_norm`, `mandelbrot`, `fannkuch`, `binary_trees`, `fasta`, `knucleotide` | C / Rust / Cheng | 21 |
| `suites/kernels/` | `lex`, `sort`, `bfs`, `hash`, `ecs`, `alloc`, `f64_dot` | C / Rust / Cheng | 21 |
| `suites/macro/` | `json`, `http_sha256`, `btree_kv` | C / Rust / Cheng | 9 |
| `suites/open_workload/` | `json_parser`, `bytecode_vm`, `kv_index`, `lzw_codec`, `graph_dijkstra`, `dom_layout` | C / Rust / Cheng | 18 |
| `suites/open_workload_dyn/` | `dyn_dom_layout`, `dyn_json_dom`, `dyn_kv_index`, `dyn_vec_push_arena` | C / Rust / Cheng | 12 |
| `suites/wasm32/` | `kernel.{c,rs,cheng}`, `pure_kernel.cheng`, `run_wasm.mjs` | C / Rust / Cheng / JS | 5 |

## Bake v46f Reference Summary (`2026-12-25`, commit `71ff5850d`, driver `a57813150587`)

Ratios `< 1.000` mean Cheng is faster. Hardware: Apple M4 Pro (14C, macOS 27.3) & AMD EPYC-Rome (Linux x86_64).

| Suite | Geomean vs C | Geomean vs Rust | Wins / Honest Regressions |
| --- | --- | --- | --- |
| **CLBG 7** (15 rounds, M4 Pro) | `0.7345×` | `0.7797×` | `6/7` vs C, `7/7` vs Rust — **`binary_trees` loses vs C (`1.012×`)** |
| **ARM64 7 kernels** (M4 Pro) | `0.5514×` | `0.6216×` | `7/7` vs C, `7/7` vs Rust |
| **Static Open Workloads 6** (5 rounds, M4 Pro) | `0.9255×` | `0.8842×` | `6/6` vs C, `6/6` vs Rust |
| **Dynamic `T[]` Workloads 4** (9 rounds, M4 Pro) | `0.840×` | `0.885×` | Real dynamic slice workloads (see JSON for per-workload ratios) |
| **Rosetta 2 x86_64** (M4 Pro) | `0.4845×` | — | `5/6 ≤ 1.00× C` (`lex` at `1.012× C`) |
| **Linux x86_64 Native** (5 rounds, EPYC-Rome) | `0.7369×` | `0.4706×` | **`3/7` vs C, `6/7` vs Rust** — loses vs C on `lex` (`1.0869×`), `sort` (`1.0834×`), `bfs` (`1.1501×`), `alloc` (`1.0587×`); loses vs Rust on `lex` (`1.1425×`) |
| **Macro 3** (15 rounds, M4 Pro) | — | — | `http_sha256` `0.422× C / 0.460× Rust`; **`btree_kv` `1.019× C`**; **`json` `1.137× C / 1.064× Rust`** |
| **WASM32 Scalar** (Node.js v24.14.0) | `1.005×` | `0.998×` | Effectively tied; WASI binary `585 B` vs Rust `627 B` (C `386 B`) |
| **WASM32 SIMD** | `0.600×` | `0.596×` | `1.803×` speedup over scalar baseline |
| **32-module Diamond DAG** (12 jobs) | — | — | `0.2279s` cold, `31.66ms` 1-leaf incr, `12.81 MB` peak RSS |
| **217-module Self-Host** (`373,114 LOC`, 12 jobs) | — | — | `9.637s` cold (Fast DAG), `151ms` warm, `77.02 MB` worker RSS, deterministic SHA-256 `5322f6b28602…` |

## Quick Start (Zero Python)

Requires `bash`, `clang`, `rustc`, and `node`.

```bash
# Verify C & Rust compile, execute, and match Bake v46f reference checksums
bash scripts/run_benchmarks.sh --suite all --iters 1

# Run a single suite with 15 interleaved rounds and export JSON
bash scripts/run_benchmarks.sh --suite clbg --iters 15 --out-json /tmp/clbg.json
```

All 27 C/Rust/Cheng checksums (`CHK=` / `CHECKSUM=`) are cross-verified against `results/bake_v46f_2026-12-25.json`. File integrity digests live in `SHA256SUMS.txt`.

## Feedback & Issues

Spot an unfair flag, algorithmic discrepancy, or methodology issue? Please open an Issue or Discussion in this repository — we welcome strict scrutiny.
