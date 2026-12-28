// Compare two release builds on the same V8 host. No audio is written to disk.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const builds = process.argv
  .slice(2)
  .map((file) => new WebAssembly.Module(fs.readFileSync(file)));
assert.equal(builds.length, 2, "pass the previous and candidate Wasm files");

function take(module, rate, frames, step) {
  const m = new WebAssembly.Instance(module).exports;
  const ptr = m.init(rate, 2, 1);
  assert(ptr && m.environment(23, 65, 7, 442) && m.action(0.2, 0.1, 0.25));
  assert(
    m.registers(7) && m.study(511) && m.horizon(0xffffffff, 0x3ffff, 36, 1),
  );
  const view = new Float32Array(m.memory.buffer, ptr, 384);
  const output = new Float32Array(3 * frames);
  const start = performance.now();
  let next = 0,
    hit = 0;
  for (let frame = 0; frame < frames;) {
    if (frame === next) {
      m.event(64, 0, hit < 5 ? 127 : 49);
      m.event(67, 0, hit === 5 ? 127 : 0);
      for (let key = 21; key <= 108; ++key) {
        m.event(0, key, 64);
        m.event(1, key, hit < 4 ? 120 : 1 + ((key * 17 + hit) % 127));
      }
      ++hit;
      next = Math.round((hit * rate * 2) / 15);
    }
    const n = Math.min(next - frame, frames - frame, step);
    m.render(0, n);
    output.set(view.subarray(0, 3 * n), 3 * frame);
    frame += n;
  }
  const elapsed = performance.now() - start;
  assert(output.every(Number.isFinite) && output.some((x) => x !== 0));
  m.event(120, 0, 0);
  m.render(0, 128);
  assert(view.every((x) => x === 0));
  return { pcm: Buffer.from(output.buffer), elapsed };
}

for (const rate of [44100, 48000, 88200, 96000, 176400, 192000]) {
  const frames = (rate === 48000 ? 4 : 0.8) * rate + 37;
  const a = take(builds[0], rate, frames, 128);
  const b = take(builds[1], rate, frames, 97);
  assert(a.pcm.equals(b.pcm), "PCM changed at " + rate);
  console.log(
    rate,
    frames,
    "frames, 3 channels identical",
    a.elapsed.toFixed(1),
    b.elapsed.toFixed(1),
    "ms",
  );
}
