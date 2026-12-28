// Exercise the distributed ABI directly. No audio files are created.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const { performance } = require("node:perf_hooks");
const file =
  process.argv[2] ||
  __dirname + "/target/wasm32-unknown-unknown/release/nocturne_live.wasm";
const moduleWasm = new WebAssembly.Module(fs.readFileSync(file));
const m = new WebAssembly.Instance(moduleWasm).exports;
const rate = 48000;
const ptr = m.init(rate, 2, 1);
assert(ptr);
const mask = Number(process.argv[3] || 0);
if (mask) assert(m.registers(mask));
if (process.argv[4]) assert(m.study(Number(process.argv[4])));
if (process.argv[5])
  assert(m.horizon(0xffffffff, 0x3ffff, Number(process.argv[5]), true));
if (process.argv[6]) assert(m.resonance(Number(process.argv[6])));
if (process.argv[7]) assert(m.treble(Number(process.argv[7])));
if (process.argv[8]) assert(m.grand(Number(process.argv[8])));
if (process.argv[9]) assert(m.concert(Number(process.argv[9])));
if (process.argv[10]) assert(m.radiation(Number(process.argv[10])));
const out = new Float32Array(m.memory.buffer, ptr, 384);

function block(y, start) {
  for (let j = 0; j < 128; j++) {
    y[start + j] = out[3 * j] + out[3 * j + 1] + out[3 * j + 2];
  }
}
function strike(keys, velocity, blocks = 375, timings = null) {
  m.event(120, 0, 0);
  m.event(64, 0, 127);
  for (const k of keys) m.event(1, k, velocity);
  const y = new Float32Array(128 * blocks);
  for (let i = 0; i < blocks; i++) {
    const start = performance.now();
    m.render(0, 128);
    if (timings) timings.push(performance.now() - start);
    block(y, 128 * i);
  }
  assert(y.every(Number.isFinite));
  const peak = y.reduce((a, x) => Math.max(a, Math.abs(x)), 0);
  assert(peak > 1e-6 && peak < 1);
  assert(y.slice(0, 576).every((x) => x === 0));
  assert.equal(out.buffer, m.memory.buffer);
  return y;
}
// Local peak estimate, not a claim of physical tuning accuracy.
function frequency(y) {
  let peak = 0,
    hz = 0;
  for (let i = 4390; i <= 4430; i++) {
    const w = (Math.PI * 2 * i) / 10 / rate;
    let a = 0,
      b = 0;
    for (let j = 2400; j < y.length; j++) {
      a += y[j] * Math.sin(w * j);
      b += y[j] * Math.cos(w * j);
    }
    const power = a * a + b * b;
    if (power > peak) {
      peak = power;
      hz = i / 10;
    }
  }
  return hz;
}
for (const pitch of [442, 440]) {
  assert(m.environment(20, 50, 0, pitch));
  const y = strike([69], 87);
  const hz = frequency(y);
  console.log("A4", pitch, "peak Hz", hz);
  assert(Math.abs(hz - pitch) < 0.3);
}
assert(!m.environment(20, 50, 0, 441));
for (let key = 21; key <= 108; key++) strike([key], 87, 16);
const chord = [36, 48, 55, 60, 64, 67, 72, 76];
strike(chord, 120, 375);
const costs = [];
strike(chord, 120, 3000, costs);
strike(
  Array.from({ length: 88 }, (_, i) => 21 + i),
  127,
  375,
  costs,
);
m.event(120, 0, 0);
m.render(0, 128);
assert(out.every((x) => x === 0));
costs.sort((a, b) => a - b);
const limit = 128000 / rate;
const ms = [0.5, 0.95, 0.99, 1].map(
  (q) => +costs[Math.floor(q * (costs.length - 1))].toFixed(4),
);
console.log({
  node: process.version,
  bytes: fs.statSync(file).size,
  rate,
  blocks: costs.length,
  ms_p50_p95_p99_max: ms,
  over: costs.filter((t) => t >= limit).length,
});
