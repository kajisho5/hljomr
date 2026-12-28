const fs = require("fs"),
  assert = require("node:assert/strict");
const m = new WebAssembly.Instance(
  new WebAssembly.Module(fs.readFileSync(process.argv[2])),
).exports;
const p = m.init(48000, 2, 1),
  pcm = new Float32Array(m.memory.buffer, p, 384);
assert(
  p &&
    m.registers(7) &&
    m.study(511) &&
    m.horizon(0xffffffff, 262143, 36, 1) &&
    m.resonance(1048575),
);
m.event(64, 0, 127);
let peak = 0,
  total = 0,
  max = 0,
  carry = 0;
console.log("second,elapsed_ms,max_backlog_ms,peak");
for (let b = 0; b < 375 * 60; b++) {
  const t = performance.now();
  if (b % 50 === 0) {
    for (let k = 21; k <= 108; k++) {
      m.event(0, k, 64);
      m.event(1, k, 120);
    }
  }
  m.render(0, 128);
  const elapsed = performance.now() - t;
  total += elapsed;
  carry = Math.max(0, carry + elapsed - 128 / 48);
  max = Math.max(max, carry);
  for (const x of pcm) peak = Math.max(peak, Math.abs(x));
  assert(peak < 2 && Number.isFinite(peak));
  if (b % 375 === 374) {
    assert(peak > 0);
    console.log(
      [(b + 1) / 375, Math.round(total), Math.round(max), peak].join(","),
    );
    total = 0;
    max = 0;
    peak = 0;
  }
}
