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
  if (mask !== null) assert(p.frame(mask));
  if (trial) assert(p.phase_probe(...trial));
  const trace = process.argv.includes("--trace");
  const samples = new Float32Array(p.memory.buffer, ptr, 384),
    data = new Float32Array(blocks * (trace ? 1920 : 384));
  for (const key of keys) p.event(1, key, v);
  for (let i = 0; i < blocks; i++) {
    if (trace) {
      const addr = p.trace(keys[0]);
      assert(addr);
      data.set(new Float32Array(p.memory.buffer, addr, 1920), i * 1920);
      continue;
    }
    p.render(0, 128);
    data.set(samples, i * 384);
  }
  assert(data.every(Number.isFinite) && data.some(Boolean));
  fs.writeFileSync(1, Buffer.from(data.buffer));
}
