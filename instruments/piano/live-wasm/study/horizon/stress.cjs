// Compare block cost with the available time. A late block is not proof of a dropout.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const rate = 48000,
  budget = 128000 / rate;
for (const flags of [0, 1, 2]) {
  const m = new WebAssembly.Instance(wasm).exports;
  const p = m.init(rate, 2, 1);
  assert(
    p &&
      m.registers(7) &&
      m.study(511) &&
      (!flags || m.horizon(0xffffffff, 0x3ffff, 36, flags === 2)),
  );
  const out = new Float32Array(m.memory.buffer, p, 384);
  for (const size of [1, 12, 88]) {
    const cost = new Float64Array(1500);
    m.event(120, 0, 0);
    m.event(64, 0, 127);
    let silent = 0,
      peak = 0;
    for (let block = -375; block < cost.length; block++) {
      if (block % 50 === 0) {
        for (let i = 0; i < size; i++) {
          const key = size === 1 ? 60 : size === 12 ? 36 + 4 * i : 21 + i;
          m.event(0, key, 64);
          m.event(1, key, 120);
        }
      }
      const t = performance.now();
      m.render(0, 128);
      if (block < 0) continue;
      cost[block] = performance.now() - t;
      let a = 0;
      for (let j = 0; j < out.length; j += 3)
        a = Math.max(a, Math.abs(out[j] + out[j + 1] + out[j + 2]));
      assert(Number.isFinite(a));
      peak = Math.max(peak, a);
      if (!a) silent++;
    }
    cost.sort();
    console.log({
      flags,
      size,
      peak,
      silent,
      p50: cost[750],
      p99: cost[1485],
      max: cost.at(-1),
      late: cost.filter((x) => x >= budget).length,
    });
  }
}
