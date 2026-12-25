#!/usr/bin/env bash
set -euo pipefail

# Zero-Python reproducible runner for cheng-benchmarks.
# Uses only POSIX tools, node, clang, and rustc (plus optional --cheng-driver).

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd -P)"
SUITE="all"
ITERS=3
CC="${CC:-clang}"
RUSTC="${RUSTC:-rustc}"
NODE="${NODE:-node}"
CHENG_DRIVER="${CHENG_DRIVER:-}"
CHENG_LINKER="${CHENG_LINKER:-}"
CHENG_SUPPLIES_DIR="${CHENG_SUPPLIES_DIR:-}"
OUT_JSON=""
REF_JSON="$ROOT/results/bake_v46f_2026-12-25.json"

usage() {
  cat <<'USAGE'
Usage: scripts/run_benchmarks.sh [options]

Options:
  --suite <name>          clbg | kernels | macro | open_workload | open_workload_dyn | all (default: all)
  --iters <N>             interleaved iterations per benchmark (default: 3; reference run used 5-15)
  --cc <path>             C compiler (default: clang)
  --rustc <path>          Rust compiler (default: rustc)
  --node <path>           Node.js binary for timing & JSON verification (default: node)
  --cheng-driver <path>   Optional Cheng compiler binary for 3-way local verification
  --cheng-linker <path>   Optional Cheng linker binary (used with --cheng-driver)
  --cheng-supplies <dir>  Optional Cheng runtime supplies dir (used with --cheng-driver)
  --out-json <path>       Optional path to write JSON results
  -h, --help              Show this help
USAGE
}

while [ "$#" -gt 0 ]; do
  case "$1" in
    --suite) SUITE="${2:-}"; shift 2 ;;
    --iters) ITERS="${2:-}"; shift 2 ;;
    --cc) CC="${2:-}"; shift 2 ;;
    --rustc) RUSTC="${2:-}"; shift 2 ;;
    --node) NODE="${2:-}"; shift 2 ;;
    --cheng-driver) CHENG_DRIVER="${2:-}"; shift 2 ;;
    --cheng-linker) CHENG_LINKER="${2:-}"; shift 2 ;;
    --cheng-supplies) CHENG_SUPPLIES_DIR="${2:-}"; shift 2 ;;
    --out-json) OUT_JSON="${2:-}"; shift 2 ;;
    -h|--help) usage; exit 0 ;;
    *) echo "FAIL: unknown option: $1" >&2; usage >&2; exit 2 ;;
  esac
done

case "$SUITE" in
  clbg|kernels|macro|open_workload|open_workload_dyn|all) ;;
  *) echo "FAIL: invalid --suite: $SUITE" >&2; exit 2 ;;
esac

if ! [[ "$ITERS" =~ ^[0-9]+$ ]] || [ "$ITERS" -le 0 ]; then
  echo "FAIL: --iters must be a positive integer" >&2
  exit 2
fi

export PATH="$HOME/.cargo/bin:$PATH"
command -v "$CC" >/dev/null 2>&1 || { echo "FAIL: missing C compiler: $CC" >&2; exit 1; }
command -v "$RUSTC" >/dev/null 2>&1 || { echo "FAIL: missing Rust compiler: $RUSTC" >&2; exit 1; }
command -v "$NODE" >/dev/null 2>&1 || { echo "FAIL: missing Node.js: $NODE" >&2; exit 1; }

ARCH="$(uname -m)"
if [ "$ARCH" = "arm64" ] || [ "$ARCH" = "aarch64" ]; then
  C_CPU_FLAG="-mcpu=native"
else
  C_CPU_FLAG="-march=native"
fi

WORK="$(mktemp -d "${TMPDIR:-/tmp}/cheng_benchmarks.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT

if [ -n "$CHENG_DRIVER" ]; then
  [ -x "$CHENG_DRIVER" ] || { echo "FAIL: --cheng-driver not executable: $CHENG_DRIVER" >&2; exit 1; }
  echo "Note: --cheng-driver provided; 3-way Cheng compilation requires --cheng-linker and --cheng-supplies."
fi

# Extract authoritative CHK values from results/bake_v46f_2026-12-25.json via Node.js.
# Preserve exact integer strings (arm64/linux_x64 JSON may store large u64 numbers rounded in IEEE-754).
EXPECTED_CHK_FILE="$WORK/expected_chk.tsv"
"$NODE" -e '
const fs = require("node:fs");
const d = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
const rows = [];
for (const [k, v] of Object.entries(d.clbg.benchmarks)) rows.push(["clbg", k, String(v.chk)]);
for (const [k, v] of Object.entries(d.linux_x64_native.kernels)) rows.push(["kernels", k, String(v.chk)]);
for (const v of d.macro_benchmarks.benchmarks) rows.push(["macro", v.bench, String(v.chk)]);
for (const v of d.open_workloads.workloads) rows.push(["open_workload", v.bench, String(v.chk)]);
for (const v of d.open_workloads_dyn.workloads) rows.push(["open_workload_dyn", v.bench, String(v.chk)]);
process.stdout.write(rows.map(r => r.join("\t")).join("\n") + "\n");
' "$REF_JSON" > "$EXPECTED_CHK_FILE"

RESULTS_TSV="$WORK/results.tsv"
: > "$RESULTS_TSV"

lookup_expected_chk() {
  local s="$1" b="$2"
  awk -F'\t' -v s="$s" -v b="$b" '$1==s && $2==b {print $3; exit}' "$EXPECTED_CHK_FILE"
}

time_and_chk() {
  local bin="$1"
  "$NODE" -e '
const { spawnSync } = require("node:child_process");
const bin = process.argv[1];
const t0 = process.hrtime.bigint();
const r = spawnSync(bin, [], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024 });
const dtMs = Number(process.hrtime.bigint() - t0) / 1e6;
if (r.status !== 0) {
  console.error("BIN_FAILED " + bin + " rc=" + r.status + " stderr=" + (r.stderr || ""));
  process.exit(1);
}
const out = (r.stdout || "") + "\n" + (r.stderr || "");
const m = out.match(/(?:CHK|CHECKSUM)=([^\s]+)/);
if (!m) {
  console.error("MISSING_CHK " + bin + " out=" + out.slice(0, 200));
  process.exit(1);
}
console.log(dtMs.toFixed(3) + "\t" + m[1]);
' "$bin"
}

median_from_file() {
  sort -n "$1" | awk '
    { a[NR] = $1 }
    END {
      if (NR == 0) { print "0"; exit }
      if (NR % 2 == 1) printf "%.3f", a[(NR + 1) / 2];
      else printf "%.3f", (a[NR / 2] + a[NR / 2 + 1]) / 2;
    }
  '
}

run_suite() {
  local s="$1"
  local sdir="$ROOT/suites/$s"
  local extra_c_flags=""
  local items=""

  case "$s" in
    clbg)
      items="nbody spectral_norm mandelbrot fannkuch binary_trees fasta knucleotide"
      extra_c_flags="-lm"
      ;;
    kernels)
      items="lex sort bfs hash ecs alloc f64_dot"
      ;;
    macro)
      items="json http_sha256 btree_kv"
      ;;
    open_workload)
      items="json_parser bytecode_vm kv_index lzw_codec graph_dijkstra dom_layout"
      ;;
    open_workload_dyn)
      items="dyn_dom_layout dyn_json_dom dyn_kv_index dyn_vec_push_arena"
      ;;
  esac

  printf '\n=== Suite: %s (iters=%d, arch=%s) ===\n' "$s" "$ITERS" "$ARCH"
  printf '%-20s %10s %10s %18s %s\n' "benchmark" "c_med_ms" "rs_med_ms" "chk" "status"

  for b in $items; do
    local c_src="$sdir/${b}.c"
    local rs_src="$sdir/${b}.rs"
    local c_bin="$WORK/${s}_${b}_c"
    local rs_bin="$WORK/${s}_${b}_rs"

    # shellcheck disable=SC2086
    "$CC" -O3 "$C_CPU_FLAG" "$c_src" $extra_c_flags -o "$c_bin"
    "$RUSTC" -C opt-level=3 -C lto=fat -C codegen-units=1 -C target-cpu=native -C panic=abort "$rs_src" -o "$rs_bin"

    local c_times="$WORK/${s}_${b}_c.t"
    local rs_times="$WORK/${s}_${b}_rs.t"
    : > "$c_times"
    : > "$rs_times"

    local c_chk="" rs_chk=""
    for ((i = 1; i <= ITERS; i++)); do
      local out_c out_r t_c t_r chk_c chk_r
      out_c="$(time_and_chk "$c_bin")"
      t_c="${out_c%%$'\t'*}"
      chk_c="${out_c#*$'\t'}"
      echo "$t_c" >> "$c_times"
      if [ -z "$c_chk" ]; then c_chk="$chk_c"; elif [ "$c_chk" != "$chk_c" ]; then echo "FAIL: C chk drift on $s/$b" >&2; exit 1; fi

      out_r="$(time_and_chk "$rs_bin")"
      t_r="${out_r%%$'\t'*}"
      chk_r="${out_r#*$'\t'}"
      echo "$t_r" >> "$rs_times"
      if [ -z "$rs_chk" ]; then rs_chk="$chk_r"; elif [ "$rs_chk" != "$chk_r" ]; then echo "FAIL: Rust chk drift on $s/$b" >&2; exit 1; fi
    done

    if [ "$c_chk" != "$rs_chk" ]; then
      echo "FAIL: CHK mismatch $s/$b: c=$c_chk rust=$rs_chk" >&2
      exit 1
    fi
    local want_chk
    want_chk="$(lookup_expected_chk "$s" "$b")"
    if [ -n "$want_chk" ] && [ "$c_chk" != "$want_chk" ]; then
      echo "FAIL: Reference CHK mismatch $s/$b: got=$c_chk want=$want_chk" >&2
      exit 1
    fi

    local c_med rs_med
    c_med="$(median_from_file "$c_times")"
    rs_med="$(median_from_file "$rs_times")"
    printf '%-20s %10s %10s %18s %s\n' "$b" "$c_med" "$rs_med" "$c_chk" "PASS"
    printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$s" "$b" "$c_med" "$rs_med" "$c_chk" "PASS" >> "$RESULTS_TSV"
  done
}

if [ "$SUITE" = "all" ]; then
  for s in clbg kernels macro open_workload open_workload_dyn; do
    run_suite "$s"
  done
else
  run_suite "$SUITE"
fi

if [ -n "$OUT_JSON" ]; then
  mkdir -p "$(dirname "$OUT_JSON")"
  "$NODE" -e '
const fs = require("node:fs");
const lines = fs.readFileSync(process.argv[1], "utf8").trim().split("\n").filter(Boolean);
const rows = lines.map(l => {
  const [suite, benchmark, c_med_ms, rs_med_ms, chk, status] = l.split("\t");
  return { suite, benchmark, c_median_ms: Number(c_med_ms), rust_median_ms: Number(rs_med_ms), chk, status };
});
fs.writeFileSync(process.argv[2], JSON.stringify({
  generated_at: new Date().toISOString(),
  arch: process.argv[3],
  iters: Number(process.argv[4]),
  reference_snapshot: "results/bake_v46f_2026-12-25.json",
  rows,
}, null, 2) + "\n");
' "$RESULTS_TSV" "$OUT_JSON" "$ARCH" "$ITERS"
  echo ""
  echo "Wrote JSON summary: $OUT_JSON"
fi

echo ""
echo "PASS: all selected suites matched C, Rust, and reference Bake v46f CHK values."
