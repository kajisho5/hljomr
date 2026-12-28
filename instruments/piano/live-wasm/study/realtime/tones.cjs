// 226–245. Disable one effect at a time. No PCM files.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const moduleWasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const full = (1 << 20) - 1;
function play(mask, key, v) {
  const m = new WebAssembly.Instance(moduleWasm).exports,
    p = m.init(48000, 2, 1);
  assert(
    p &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(-1, 262143, 36, 1) &&
      m.resonance(full) &&
      m.treble(15) &&
      m.grand(full) &&
      m.concert(mask | (1 << 20)) &&
      m.action(0, 0.15, 0.25),
  );
  const view = new Float32Array(m.memory.buffer, p, 384),
    out = new Float32Array(384 * 225);
  m.event(1, key, v);
  for (let i = 0; i < 225; i++) {
    if (i === 44) m.event(0, key, 64);
    if (i === 56) m.event(1, key, v);
    if (i === 105) m.event(0, key, 64);
    m.render(0, 128);
    out.set(view, i * 384);
  }
  assert(out.every(Number.isFinite) && out.some((x) => x !== 0));
  return out;
}
function delta(a, b, x, y) {
  let sum = 0,
    d = 0;
  for (let i = x * 144; i < y * 144; i++) {
    sum += a[i] ** 2;
    d += (a[i] - b[i]) ** 2;
  }
  return d ? (10 * Math.log10(d / sum)).toFixed(2) : "identical";
}
console.log("experiment,key,velocity,attack_db,hold_db,release_db");
for (const v of [38, 115]) {
  const cache = new Map();
  for (let e = 226; e <= 245; e++) {
    const key = e === 235 ? 90 : 96;
    if (!cache.has(key)) cache.set(key, play(full, key, v));
    const a = cache.get(key),
      b = play(full ^ (1 << (e - 226)), key, v);
    assert.notEqual(delta(a, b, 0, 600), "identical", "no change " + e);
    console.log(
      [
        e,
        key,
        v,
        delta(a, b, 0, 60),
        delta(a, b, 60, 280),
        delta(a, b, 280, 600),
      ].join(","),
    );
  }
}
