// One fixed omnidirectional virtual capsule in free air. Three radiators.
// No recordings or files except the compiled instrument and numeric output.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const { capsule } = require("../../../../shared/microphones/microphones.js");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const rate = 48000;
const mic = capsule({ x: 0.76, z: 1.2, h: 0.25, model: "omni" });
const paths = [
  [0.47, 1.58, 0],
  [1.12, 0.78, 0],
  [0.76, 1.2, -0.04],
].map(([x, z, h]) => {
  const { distance, amplitude } = mic.pickup({ x, z, h });
  return [Math.round((distance * rate) / 344), amplitude / 3];
});
function take(keys, v, flags, base, pedal = 0, spread = 2) {
  const m = new WebAssembly.Instance(wasm).exports;
  const ptr = m.init(rate, spread, 1);
  assert(ptr && m.registers(base) && m.study(flags));
  const data = new Float32Array(m.memory.buffer, ptr, 384);
  m.event(64, 0, pedal);
  for (const k of keys) m.event(1, k, v);
  const y = new Float64Array(rate * 2.5 + 256);
  for (let start = 0; start < rate * 2.5; start += 128) {
    if (keys.length > 1 && start === 24064)
      for (const k of keys) m.event(0, k, 87);
    m.render(0, 128);
    for (let c = 0; c < 3; c++) {
      const [lag, w] = paths[c];
      for (let j = 0; j < 128; j++) y[start + j + lag] += w * data[j * 3 + c];
    }
  }
  assert(y.every(Number.isFinite));
  let windows = [];
  const edges = [0, 30, 250, 2000, 2400].map(
    (t) => 576 + 48 * t + Math.min(...paths.map((x) => x[0])),
  );
  for (let i = 1; i < edges.length; i++) {
    let sum = 0,
      hf = 0;
    for (let j = edges[i - 1]; j < edges[i]; j++) {
      sum += y[j] ** 2;
      hf += (y[j] - y[j - 1]) ** 2;
    }
    windows.push((10 * Math.log10(sum / (edges[i] - edges[i - 1]))).toFixed(3));
    if (i === 1) windows.push(Math.sqrt(hf / sum).toFixed(5));
  }
  console.log(
    [keys.join("+"), v, base, flags, pedal, spread, ...windows].join(","),
  );
}
console.log(
  "keys,velocity,registers,flags,pedal,spread,attack_dBFS,attack_difference_ratio,early_dBFS,body_dBFS,tail_dBFS",
);
for (const k of [21, 33, 45, 46, 48, 49, 58, 59, 60, 72, 84, 96, 108]) {
  for (const flags of [0, 511]) take([k], 87, flags, 7);
  if (k >= 84) for (const flags of [0, 4, 8, 16]) take([k], 87, flags, 0);
  if (k >= 84) for (const flags of [479, 383]) take([k], 87, flags, 7);
}
for (const k of [38, 63, 93])
  for (const v of [57, 104])
    for (const flags of [0, 511]) take([k], v, flags, 7);
for (const pedal of [0, 64, 127])
  for (const spread of [0, 2])
    take([48, 55, 60, 64, 67], 87, 511, 7, pedal, spread);
