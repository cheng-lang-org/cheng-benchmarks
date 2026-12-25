import fs from "node:fs";

const args = process.argv.slice(2);
if (args.length < 2) {
  console.error("Usage: node run_wasm.mjs <rust.wasm> <c.wasm> [rounds] [cheng.wasm]");
  process.exit(2);
}
const [rustPath, cPath, roundsArg = "7", chengPath = ""] = args;
const rounds = Number.parseInt(roundsArg, 10);
if (!Number.isInteger(rounds) || rounds <= 0) {
  console.error("rounds must be a positive integer");
  process.exit(2);
}

const entries = [
  { name: "rust", bytes: fs.readFileSync(rustPath) },
  { name: "c", bytes: fs.readFileSync(cPath) },
];
if (chengPath) {
  entries.push({ name: "cheng", bytes: fs.readFileSync(chengPath) });
}

async function runOnce(mod) {
  let stdout = "";
  let mem = null;
  let exitCode = 0;
  const wasi = {
    args_sizes_get: (a, b) => { const d = new DataView(mem.buffer); d.setUint32(a, 0, true); d.setUint32(b, 0, true); return 0; },
    args_get: () => 0,
    environ_sizes_get: (a, b) => { const d = new DataView(mem.buffer); d.setUint32(a, 0, true); d.setUint32(b, 0, true); return 0; },
    environ_get: () => 0,
    fd_prestat_get: () => 8, fd_prestat_dir_name: () => 8, fd_fdstat_get: () => 0,
    fd_close: () => 0, fd_read: () => 0, fd_seek: () => 0, fd_sync: () => 0, path_open: () => 44,
    clock_time_get: (_id, _prec, outPtr) => { new DataView(mem.buffer).setBigUint64(outPtr, 0n, true); return 0; },
    fd_write: (fd, ip, il, np) => {
      const dv = new DataView(mem.buffer), u8 = new Uint8Array(mem.buffer);
      let w = 0;
      for (let i = 0; i < il; i++) {
        const ptr = dv.getUint32(ip + i * 8, true), len = dv.getUint32(ip + i * 8 + 4, true);
        if (fd === 1 || fd === 2) stdout += Buffer.from(u8.subarray(ptr, ptr + len)).toString("utf8");
        w += len;
      }
      dv.setUint32(np, w, true);
      return 0;
    },
    proc_exit: (code) => { exitCode = code; throw { __wasi_exit: true, code }; },
  };
  const inst = await WebAssembly.instantiate(mod, { wasi_snapshot_preview1: wasi });
  mem = inst.exports.memory;
  const t0 = process.hrtime.bigint();
  if (typeof inst.exports.wasm_bench_run === "function") {
    const val = BigInt.asUintN(64, inst.exports.wasm_bench_run(20000000));
    stdout = `CHK=${val.toString()}\n`;
  } else {
    try { inst.exports._start(); } catch (e) { if (!e || !e.__wasi_exit) throw e; }
  }
  const ms = Number(process.hrtime.bigint() - t0) / 1e6;
  return { exitCode, stdout, ms };
}

function median(xs) {
  const s = [...xs].sort((a, b) => a - b);
  const m = Math.floor(s.length / 2);
  return s.length % 2 === 1 ? s[m] : (s[m - 1] + s[m]) / 2;
}

const compiled = await Promise.all(entries.map(async (e) => ({ ...e, mod: await WebAssembly.compile(e.bytes), times: [], chk: null })));
for (let r = 0; r < rounds; r++) {
  for (const item of compiled) {
    const res = await runOnce(item.mod);
    if (res.exitCode !== 0) throw new Error(`${item.name} exited ${res.exitCode}`);
    const m = res.stdout.match(/CHK=(\d+)/);
    if (!m) throw new Error(`${item.name} missing CHK in stdout: ${res.stdout}`);
    if (item.chk === null) item.chk = m[1];
    else if (item.chk !== m[1]) throw new Error(`${item.name} internal CHK drift`);
    item.times.push(res.ms);
  }
}

const refChk = compiled[0].chk;
for (const item of compiled) {
  if (item.chk !== refChk) throw new Error(`CHK mismatch: ${item.name}=${item.chk} vs ${compiled[0].name}=${refChk}`);
}
console.log(JSON.stringify({
  rounds,
  chk: refChk,
  results: compiled.map((c) => ({
    name: c.name,
    wasm_bytes: c.bytes.length,
    median_ms: Number(median(c.times).toFixed(3)),
    best_ms: Number(Math.min(...c.times).toFixed(3)),
  })),
}, null, 2));
