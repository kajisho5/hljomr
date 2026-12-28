// Compare the two contact representations on one full chord, then retrigger
// all 88 with pedals. No microphone or monitor correction in these metrics.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
function run(rate, mask, velocity, hard, step, cycles) {
  const m = new WebAssembly.Instance(wasm).exports,
    p = m.init(rate, 2, 1);
  assert(
    p &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(-1, 262143, 36, 1) &&
      m.resonance(1048575) &&
      m.action(hard, 0.15, 0.25) &&
      m.treble(mask),
  );
  const a = new Float32Array(m.memory.buffer, p, 384),
    interval = Math.round(rate * 0.128),
    z = new Float32Array(interval * cycles * 3);
  m.event(64, 0, 127);
  for (let c = 0; c < cycles; c++) {
    for (let k = 21; k <= 108; k++) {
      m.event(0, k, 64);
      m.event(1, k, velocity);
    }
    for (let i = 0; i < interval; i += step) {
      const n = Math.min(step, interval - i);
      m.render(0, n);
      z.set(a.subarray(0, n * 3), 3 * (c * interval + i));
    }
  }
  assert(z.every(Number.isFinite) && z.some((v) => v !== 0));
  m.event(120, 0, 0);
  m.render(0, 128);
  assert(a.every((v) => v === 0));
  return z;
}
console.log("rate,velocity,hardness,error_db,level_delta_db,peak,first_frame");
for (const rate of [44100, 48000, 88200, 96000, 176400, 192000]) {
  for (const [v, h] of [
    [38, 0],
    [120, 0],
    [127, 1],
  ]) {
    const x = run(rate, 0, v, h, 128, 1),
      y = run(rate, 1, v, h, 97, 1);
    let a = 0,
      d = 0,
      b = 0,
      p = 0;
    for (let j = 0; j < x.length; j++) {
      a += x[j] ** 2;
      d += (x[j] - y[j]) ** 2;
      b += y[j] ** 2;
      p = Math.max(p, Math.abs(y[j]));
    }
    assert(d / a < 1e-5 && Math.abs(b / a - 1) < 0.001);
    console.log(
      [
        rate,
        v,
        h,
        (10 * Math.log10(d / a)).toFixed(3),
        (10 * Math.log10(b / a)).toFixed(5),
        p.toFixed(6),
        Math.floor(y.findIndex((x) => Math.abs(x) > 1e-9) / 3),
      ].join(","),
    );
  }
  const u = run(rate, 15, 120, 0, 128, 2),
    w = run(rate, 15, 120, 0, 97, 2);
  assert(Buffer.from(u.buffer).equals(Buffer.from(w.buffer)));
}
