// Verify the single-frame taps against normal blocks without storing audio.
const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const [normal, probe] = process.argv
  .slice(2)
  .map((p) => new WebAssembly.Module(readFileSync(p)));
for (const id of [1200, 1300]) {
  const [a, b] = [normal, probe].map(
    (module) => new WebAssembly.Instance(module).exports,
  );
  assert(!a.trace && !a.phase_probe && b.trace && b.phase_probe);
  const [ptr] = [a, b].map((m) => {
    const p = m.init(48000, 2, 1);
    assert(p && m.prepare_profile(id) && m.action(0, 0.15, 0.25));
    for (const k of [86, 90, 93]) m.event(1, k, 76);
    return p;
  });
  const x = new Uint32Array(a.memory.buffer, ptr, 384);
  for (let block = 0; block < 450; block++) {
    a.render(0, 128);
    const y = new Uint32Array(b.memory.buffer, b.trace(86), 1920);
    for (let i = 0; i < 128; i++)
      for (let j = 0; j < 3; j++) assert.equal(x[3 * i + j], y[15 * i + 6 + j]);
  }
  console.log(id, "verified 57600 frames, 3 channels");
}
