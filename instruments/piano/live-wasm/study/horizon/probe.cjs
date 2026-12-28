// EXP53–102. Remove exactly one term. Input is a mechanical test sequence.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const ALL = 2 ** 50 - 1;
const routine = [
  [0, 64, 0, 59],
  [0, 1, 33, 118],
  [0, 1, 60, 92],
  [0, 1, 96, 115],
  [9, 66, 0, 127],
  [12, 1, 61, 55],
  [19, 1, 62, 64],
  [25, 1, 63, 74],
  [30, 0, 60, 95],
  [31, 1, 60, 119],
  [41, 0, 33, 106],
  [48, 0, 60, 80],
  [51, 0, 61, 72],
  [52, 0, 62, 72],
  [53, 0, 63, 54],
  [55, 64, 0, 127],
  [60, 67, 0, 112],
  [66, 1, 72, 83],
  [80, 64, 0, 0],
  [89, 64, 0, 121],
  [96, 0, 72, 110],
  [103, 66, 0, 0],
  [114, 64, 0, 0],
  [120, 0, 96, 82],
  [142, 1, 21, 40],
  [170, 0, 21, 38],
];
function render(bits = ALL, count = 36, fast = true) {
  const m = new WebAssembly.Instance(wasm).exports;
  const p = m.init(48000, 2, 1);
  assert(
    p &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(bits >>> 0, Math.floor(bits / 2 ** 32), count, fast),
  );
  assert(
    m.hall(0.62, 18, 0.48, 0.65) &&
      m.action(0, 0.15, 0.42) &&
      m.environment(28, 70, 96, 440),
  );
  const x = new Float32Array(m.memory.buffer, p, 384),
    y = new Float32Array(240 * 384);
  let at = 0;
  for (let block = 0; block < 240; block++) {
    while (routine[at]?.[0] === block) {
      m.event(...routine[at++].slice(1));
    }
    m.render(0, 128);
    y.set(x, block * 384);
  }
  assert(y.every(Number.isFinite));
  m.event(120, 0, 0);
  m.render(0, 128);
  assert(x.every((v) => v === 0));
  return y;
}
function diff(a, b, start, end) {
  let energy = 0,
    error = 0;
  for (let i = start * 384; i < end * 384; i++) {
    energy += a[i] ** 2;
    error += (a[i] - b[i]) ** 2;
  }
  return error === 0 ? "same" : (10 * Math.log10(error / energy)).toFixed(4);
}
const ref = render();
console.log("omit,all_error_dB,attack_dB,repeat_dB,pedal_dB,release_dB");
for (let i = 53; i <= 102; i++) {
  const y = render(ALL - 2 ** (i - 53));
  console.log(
    [
      i,
      ...[
        [0, 240],
        [0, 12],
        [12, 55],
        [55, 114],
        [114, 240],
      ].map(([a, b]) => diff(ref, y, a, b)),
    ].join(","),
  );
}
