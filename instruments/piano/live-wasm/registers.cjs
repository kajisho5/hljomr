// EXP50/51: all-register diagnostics. Raw channels only, no external samples.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const file =
  process.argv[2] ||
  __dirname + "/target/wasm32-unknown-unknown/release/nocturne_live.wasm";
const m = new WebAssembly.Instance(
  new WebAssembly.Module(fs.readFileSync(file)),
).exports;
const rate = 48000,
  ptr = m.init(rate, 2, 1);
assert(ptr && m.environment(20, 50, 0, 440));
const mask = Number(process.argv[3] || 0);
if (mask) assert(m.registers(mask));
const smooth = (t) => {
  const x = Math.max(0, Math.min(1, t));
  return x * x * (3 - 2 * x);
};
const raw = new Float32Array(m.memory.buffer, ptr, 384);
const db = (x) => 20 * Math.log10(x);
function rms(x, a, b) {
  const lo = 48 * a,
    hi = 48 * b;
  let e = 0;
  for (let j = lo; j < hi; j++) e += x[j] * x[j];
  return Math.sqrt(e / (hi - lo));
}
function projection(x, f) {
  let a = 0,
    b = 0;
  const length = 11520;
  for (let j = 0; j < length; j++) {
    const v =
      x[960 + j] * (0.5 - 0.5 * Math.cos((2 * Math.PI * j) / (length - 1)));
    const angle = (2 * Math.PI * j * f) / rate;
    a += v * Math.sin(angle);
    b += v * Math.cos(angle);
  }
  return Math.hypot(a, b);
}
function inspect(k, v) {
  m.event(120, 0, 0);
  m.event(1, k, v);
  const y = new Float32Array(rate * 2),
    board = new Float32Array(rate * 2);
  for (let i = 0; i < y.length; i += 128) {
    m.render(0, 128);
    for (let j = 0; j < 128; j++) {
      board[i + j] = raw[3 * j + 2];
      y[i + j] = raw[3 * j] + raw[3 * j + 1] + raw[3 * j + 2];
    }
  }
  assert(y.every(Number.isFinite));
  const f = 440 * 2 ** ((k - 69) / 12);
  const partials = [];
  const count = mask & 1 && k < 54 ? 30 : 14;
  const B =
    0.00018 +
    (mask & 4 ? 0.0015 * smooth((k - 72) / 12) * smooth((k - 72) / 36) : 0);
  for (let n = 1; n <= count; n++) {
    const hz = n * f * Math.sqrt((1 + B * n * n) / (1 + B));
    if (hz > 18000) break;
    partials.push(n <= 4 ? projection(y, hz) : 0);
  }
  const early = rms(y, 20, 260);
  const fields = [
    db(early),
    db(rms(board, 20, 260) / early),
    db(rms(y, 450, 550) / early),
    db(rms(y, 900, 1000) / early),
    db(rms(y, 1700, 2000) / early),
    ...partials.slice(1, 4).map((x) => db(x / partials[0])),
  ];
  console.log(
    [k, v, partials.length, ...fields.map((x) => x.toFixed(2))].join(","),
  );
}
console.log(
  "midi,velocity,partials,early_dBFS,board_over_mix_dB,mid_dB,late_dB,tail_dB,H2_H1_dB,H3_H1_dB,H4_H1_dB",
);
for (let k = 21; k <= 108; k++) for (const v of [40, 87, 120]) inspect(k, v);
