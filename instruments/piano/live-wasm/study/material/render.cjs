const blocks = process.argv.includes("--long") ? 900 : 450;
// Stream the three physical radiators. One independent piano per take.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
for (const [model, mask, keys, v, trial] of JSON.parse(
  fs.readFileSync(0, "utf8"),
)) {
  const p = new WebAssembly.Instance(wasm).exports,
    ptr = p.init(48000, 2, 1);
  assert(ptr && p.prepare_profile(model) && p.action(0, 0.15, 0.25));
  if (trial?.length === 2) assert(p.material_probe(keys[0], ...trial));
  if (trial?.length === 4) assert(p.phase_probe(...trial));
  if (trial?.length === 6) {
    assert(p.phase_probe(...trial.slice(0, 4)));
    assert(p.material_probe(keys[0], trial[4], trial[5]));
  }
  const samples = new Float32Array(p.memory.buffer, ptr, 384),
    data = new Float32Array(blocks * 384);
  for (const key of keys) p.event(1, key, v);
  if (mask !== null) throw Error("use null mask");
  if (trial?.length === 1) assert(p.soft_probe(keys[0], 2, trial[0], 1));
  if (trial?.length === 5) {
    assert(p.soft_probe(keys[0], 1, trial[0], trial[1]));
    assert(p.soft_probe(keys[0], 3, trial[2], trial[3]));
    assert(p.soft_probe(keys[0], 2, trial[4], 1));
  }
  for (let i = 0; i < blocks; i++) {
    p.render(0, 128);
    data.set(samples, i * 384);
  }
  assert(data.every(Number.isFinite) && data.some(Boolean));
  fs.writeFileSync(1, Buffer.from(data.buffer));
}
