// EXP121–140. Only the indicated term is removed. One physical instance
// per independent rendering, with a common frame clock for all its keys.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const all = (1 << 20) - 1;
function render(mask, keys, velocity, rate = 48000, step = 128) {
  const m = new WebAssembly.Instance(wasm).exports,
    ptr = m.init(rate, 2, 1);
  assert(
    ptr &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(0xffffffff, 262143, 36, 1) &&
      m.resonance(mask),
  );
  assert(!m.resonance(1 << 20));
  assert(
    m.action(0, 0.15, 0.25) &&
      m.hall(0.66, 16, 0.35, 0.7) &&
      m.environment(20, 50, 0, 440),
  );
  const x = new Float32Array(m.memory.buffer, ptr, 384);
  const frames = Math.round(rate * 0.6),
    release = Math.round(rate * 0.28);
  const out = new Float32Array(frames * 3);
  for (const k of keys) m.event(1, k, velocity);
  for (let i = 0; i < frames;) {
    if (i === release) for (const k of keys) m.event(0, k, 72);
    const n = Math.min(step, (i < release ? release : frames) - i);
    m.render(0, n);
    out.set(x.subarray(0, 3 * n), 3 * i);
    i += n;
  }
  assert(out.every(Number.isFinite) && out.some((v) => v !== 0));
  m.event(120, 0, 0);
  m.render(0, 128);
  assert(x.every((v) => v === 0));
  return out;
}
function stats(a, b, start, end) {
  let total = 0,
    err = 0;
  for (let i = start * 144; i < end * 144; i++) {
    total += a[i] ** 2;
    err += (a[i] - b[i]) ** 2;
  }
  return err === 0 ? "same" : (10 * Math.log10(err / total)).toFixed(4);
}
console.log("exp,keys,velocity,attack_db,hold_db,release_db");
for (let velocity of [38, 115]) {
  const refs = new Map();
  for (let exp = 121; exp <= 140; exp++) {
    const keys =
      exp < 125
        ? [84, 96, 108]
        : exp < 128
          ? [21, 33, 45]
          : exp <= 130
            ? [55, 60, 69]
            : [33, 60, 96];
    const label = keys.join("-");
    if (!refs.has(label)) refs.set(label, render(all, keys, velocity));
    const a = refs.get(label),
      b = render(all ^ (1 << (exp - 121)), keys, velocity);
    const row = [
      stats(a, b, 0, 60),
      stats(a, b, 60, 280),
      stats(a, b, 280, 600),
    ];
    console.log([exp, label, velocity, ...row].join(","));
    assert(
      row.some((s) => s !== "same"),
      exp + " inactive",
    );
  }
}
for (const rate of [44100, 48000, 88200, 96000, 176400, 192000]) {
  const a = render(all, [21, 60, 108], 119, rate);
  const b = render(all, [21, 60, 108], 119, rate, 97);
  assert(
    Buffer.from(a.buffer).equals(Buffer.from(b.buffer)),
    rate + " partition",
  );
  console.error("partition and reset", rate);
}
