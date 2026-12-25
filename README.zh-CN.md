# cheng-benchmarks（中文说明）

本仓库公开 [cheng-lang.org/performance/](https://cheng-lang.org/performance/) 背后的全部基准源码、零 Python 复现脚本与原始参考数据（**含全部公开落后项**）。

## 透明声明

Cheng 编译器与全部在用生产库当前均维护在**私有** `cheng-lang` 主仓内，因此我们不将其宣传为“全仓开源”。目前可在 [github.com/cheng-lang-org](https://github.com/cheng-lang-org) 公开查验的现役内容包括：

- 本仓库 `cheng-benchmarks`：全部 **27 项 × 3 语言 = 81 份基准源码**、WASM32 测试核、零 Python 复现脚本、`Bake v46f (2026-12-25)` 原始 JSON 及 Issues / Discussions；
- 零安装在线演示：[cheng-lang.org/browser/](https://cheng-lang.org/browser/) 与 [cheng-lang.org/code/](https://cheng-lang.org/code/)。

（注：组织下其他早期独立仓库仅作历史快照，并非当前在用库。）

## Bake v46f 核心数据与公开落后项（`2026-12-25`，commit `71ff5850d`，driver `a57813150587`）

比值 `< 1.000` 表示 Cheng 更快：

- **CLBG 7 项**（M4 Pro，15 轮）：`0.7345× C`（`6/7` 胜，`binary_trees` 为 **`1.012× C`**）、`0.7797× Rust`（`7/7` 胜）；
- **ARM64 7 核心**（M4 Pro）：`0.5514× C / 0.6216× Rust`（`7/7` 双胜）；
- **静态开放保留集 6 项**：`0.9255× C / 0.8842× Rust`（`6/6` 双胜）；
- **动态 `T[]` 负载 4 项**：`0.840× C / 0.885× Rust`；
- **EPYC-Rome Linux x86_64 原生 7 核**（5 轮）：`0.7369× C / 0.4706× Rust`（`3/7` 胜 C，`6/7` 胜 Rust；**落后项**：`lex` `1.0869× C / 1.1425× Rust`、`sort` `1.0834× C`、`bfs` `1.1501× C`、`alloc` `1.0587× C`）；
- **Macro 3 项**（15 轮）：`http_sha256` `0.422× C / 0.460× Rust`；**`btree_kv` `1.019× C`**；**`json` `1.137× C / 1.064× Rust`**；
- **WASM32**：标量 `1.005× C / 0.998× Rust`（持平，WASI `585 B` vs Rust `627 B` vs C `386 B`）；SIMD `0.600× C / 0.596× Rust`；
- **编译规模**：32 模块冷编 `0.2279 s` / 单叶增量 `31.66 ms` / 峰值 `12.81 MB`；217 模块 `373,114 LOC` 自宿主 Fast DAG 冷编 `9.637 s` / 热编 `151 ms` / 每 worker 峰值 `77.02 MB` / 确定性 SHA-256 `5322f6b28602…`。

## 一键复现（零 Python，需 `bash` / `clang` / `rustc` / `node`）

```bash
bash scripts/run_benchmarks.sh --suite all --iters 1
bash scripts/run_benchmarks.sh --suite clbg --iters 15 --out-json /tmp/clbg.json
```

如发现编译参数不公平或实现差异，欢迎提交 Issue 或 Discussion。
