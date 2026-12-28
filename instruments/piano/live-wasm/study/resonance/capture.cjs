// EXP119, 141–150. Run against the separate listening room checkout.
// Requires node-web-audio-api. Never writes audio or imports a recording.
const { OfflineAudioContext } = require("node-web-audio-api");
const fs = require("node:fs"),
  vm = require("node:vm"),
  assert = require("node:assert/strict");
const read = (name) => fs.readFileSync(process.argv[2] + "/" + name);
const { Room, PhysicalSource, Monitor } = vm.runInNewContext(
  [
    "microphones",
    "capture",
    "placements",
    "monitor",
    "field",
    "room",
    "live-processor",
  ]
    .map((n) => read(n + ".js").toString())
    .join("\n") + "\n;({Room,PhysicalSource,Monitor})",
  { Float32Array },
);
const wasm = new WebAssembly.Module(read("horizon.wasm"));
const rate = 48000,
  frames = rate * 2;
function synth(velocity, n) {
  const p = new PhysicalSource(wasm, rate);
  const m = p.core;
  assert(
    m.registers(7) &&
      m.study(511) &&
      m.horizon(0xffffffff, 262143, 36, 1) &&
      m.resonance(1048575),
  );
  m.hall(0.6, 16, 0.35, 0.7);
  for (let k of n === 88
    ? Array.from({ length: 88 }, (_, i) => i + 21)
    : [33, 60, 96])
    m.event(1, k, velocity);
  const pcm = [0, 1, 2].map(() => new Float32Array(frames));
  for (let i = 0; i < frames; i += 128) {
    if (i === 16384) m.event(123, 0, 0);
    p.render(128);
    for (let j = 0; j < 128; j++)
      for (let k = 0; k < 3; k++) pcm[k][i + j] = p.data[j * 3 + k] * 4;
  }
  return pcm;
}
const { state } = Room;
state.lid = 0.6;
state.capture = {
  field: 1023,
  audience: 0.35,
  detail: true,
  walls: "stone",
  floor: "timber",
  ceiling: "textile",
  depth: 22,
  height: 8,
  temp: 20,
  rh: 50,
  drive: 0,
};
async function render(pcm, mask) {
  state.capture.field = mask;
  const ac = new OfflineAudioContext(2, frames, rate);
  const source = ac.createBufferSource(),
    b = ac.createBuffer(3, frames, rate);
  for (let j = 0; j < 3; j++) b.copyToChannel(pcm[j], j);
  source.buffer = b;
  const room = Room.create(ac, source, true);
  source.start(0);
  const out = await ac.startRendering();
  room.dispose();
  const a = [0, 1].map((i) => out.getChannelData(i).slice());
  for (let x of a) assert(x.every(Number.isFinite) && x.some((v) => v !== 0));
  return a;
}
function diff(a, b, start, end) {
  let numerator = 0,
    denominator = 0;
  for (let j = 0; j < 2; j++)
    for (let i = start; i < end; i++) {
      numerator += (a[j][i] - b[j][i]) ** 2;
      denominator += a[j][i] ** 2;
    }
  return numerator
    ? (10 * Math.log10(numerator / denominator)).toFixed(4)
    : "same";
}
const curve = Monitor.curve();
function level(signals, n, v, gain) {
  let count = 0,
    peak = 0,
    raw = 0,
    energy = 0,
    err = 0;
  for (const signal of signals)
    for (const x of signal) {
      const input = x * 0.6 * gain;
      const index = Math.min(32767.999999, Math.max(0, (input + 1) * 16384));
      const i = Math.floor(index);
      const y = curve[i] + (index - i) * (curve[i + 1] - curve[i]);
      count += Math.abs(input * 4) > 0.75;
      raw = Math.max(raw, Math.abs(input * 4));
      peak = Math.max(peak, Math.abs(y));
      energy += y * y;
      err += (y - input * 4) ** 2;
    }
  assert(peak <= 0.971);
  console.error(
    [
      n,
      v,
      gain,
      raw.toFixed(4),
      peak.toFixed(4),
      Math.sqrt(energy / (2 * frames)).toFixed(6),
      count,
      (err / energy).toExponential(3),
    ].join(","),
  );
}
(async () => {
  console.log("exp,first_100ms_db,hold_db,tail_db");
  const pcm = synth(115, 3),
    a = await render(pcm, 1023);
  for (let i = 0; i < 10; i++) {
    const b = await render(pcm, 1023 ^ (1 << i));
    const row = [
      diff(a, b, 0, 4800),
      diff(a, b, 4800, 16384),
      diff(a, b, 16384, frames),
    ];
    assert(row.some((v) => v !== "same"));
    console.log([141 + i, ...row].join(","));
  }
  console.error(
    "keys,velocity,trim,linear_peak,protected_peak,rms,knee_samples,relative_squared_error",
  );
  for (let [n, v] of [
    [3, 38],
    [3, 80],
    [3, 115],
    [88, 120],
  ]) {
    const pair = n === 3 && v === 115 ? a : await render(synth(v, n), 1023);
    for (let gain of [1, 2, 3]) level(pair, n, v, gain);
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
