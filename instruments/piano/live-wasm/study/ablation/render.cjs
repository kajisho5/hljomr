// 2.4 seconds of three physical paths per take. No sample files.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const phase = {
  1402: [2.15, 0.9, 1.95, 1],
  1403: [1.62, 1.1, 1.95, 1],
  1404: [1.62, 0.9, 1.35, 1],
  1406: [1.62, 1, 1.95, 1],
};
const gain = { 1407: 0, 1408: 0.5, 1409: 0.75 };
for (const [id, keys, velocity, release] of JSON.parse(
  fs.readFileSync(0, "utf8"),
)) {
  const p = new WebAssembly.Instance(wasm).exports;
  const ptr = p.init(48000, 2, 1);
  assert(
    ptr &&
      p.prepare_profile(id === 1410 ? 1410 : 1400) &&
      p.action(0, 0.15, 0.25),
  );
  if (phase[id]) assert(p.phase_probe(...phase[id]));
  if (id === 1405) assert(p.material_probe(86, 7, 1));
  const samples = new Float32Array(p.memory.buffer, ptr, 384);
  const data = new Float32Array(900 * 384);
  for (const key of keys) p.event(1, key, velocity);
  if (Object.hasOwn(gain, id)) assert(p.winding_probe(28, gain[id]));
  for (let i = 0; i < 900; i++) {
    if (i === release) for (const key of keys) p.event(0, key, 64);
    p.render(0, 128);
    data.set(samples, i * 384);
  }
  assert(data.every(Number.isFinite) && data.some(Boolean));
  fs.writeFileSync(1, Buffer.from(data.buffer));
}
