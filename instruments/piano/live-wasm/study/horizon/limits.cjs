// EXP103–112. Supply SIMD and scalar builds from the same revision.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const {
  Worker,
  isMainThread,
  parentPort,
  workerData,
} = require("node:worker_threads");
const load = (path) => new WebAssembly.Module(fs.readFileSync(path));
const wasm = isMainThread ? load(process.argv[2]) : workerData;
function create(
  rate,
  count = 36,
  fast = true,
  module = wasm,
  bits = 2 ** 50 - 1,
) {
  const m = new WebAssembly.Instance(module).exports;
  const p = m.init(rate, 2, 1);
  assert(
    p &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(bits >>> 0, Math.floor(bits / 2 ** 32), count, fast),
  );
  return { m, out: new Float32Array(m.memory.buffer, p, 384) };
}
function play(unit, keys, v = 87, n = 188) {
  const { m, out } = unit;
  m.event(120, 0, 0);
  for (const k of keys) m.event(1, k, v);
  const y = new Float32Array(n * 128);
  for (let i = 0; i < n; i++) {
    m.render(0, 128);
    for (let j = 0; j < 128; j++)
      y[i * 128 + j] = out[j * 3] + out[j * 3 + 1] + out[j * 3 + 2];
  }
  assert(y.every(Number.isFinite) && y.some((x) => x !== 0));
  return y;
}
const energy = (y) => y.reduce((a, b) => a + b * b, 0);
const ratio = (a, b) =>
  b === 0 ? "identical" : (10 * Math.log10(b / a)).toFixed(4);
const error = (ref, test) =>
  ratio(energy(ref), energy(ref.map((x, i) => x - test[i])));
const chord = [36, 48, 55, 60, 64, 67, 72, 76, 84, 96];
const trial = (keys) => play(create(48000), keys);
if (!isMainThread) {
  parentPort.on("message", (keys) =>
    parentPort.postMessage(energy(trial(keys))),
  );
  parentPort.postMessage("ready");
} else
  run().catch((e) => {
    console.error(e);
    process.exitCode = 1;
  });
async function run() {
  const full = play(create(48000, 36, false), chord);
  const same = play(create(48000, 36, true), chord);
  console.log("103, fast contact vs fixed 12 ms, dB", error(full, same));
  for (const key of [21, 45, 60, 84, 96, 108]) {
    const a = play(create(48000, 36, false), [key]);
    console.log(
      "103, key, dB",
      key,
      error(a, play(create(48000, 36, true), [key])),
    );
  }
  // EXP104. Simplified masking proxy: residual-to-signal per 1/3-octave
  // band in 20 ms windows. No pruning in the instrument.
  const reduced = play(create(48000, 24), chord);
  let below = 0,
    total = 0;
  for (let f = 50; f < 16000; f *= 2 ** (1 / 3)) {
    const w = (2 * Math.PI * f) / 48000,
      r = Math.exp(-w * 0.1155),
      k = 2 * r * Math.cos(w);
    let a = 0,
      b = 0,
      d = 0,
      e = 0,
      s = 0,
      t = 0;
    for (let i = 0; i < same.length; i++) {
      let p = same[i] + k * a - r * r * b,
        q = same[i] - reduced[i] + k * d - r * r * e;
      s += (p - b) ** 2;
      t += (q - e) ** 2;
      b = a;
      a = p;
      e = d;
      d = q;
      if (i % 960 === 959) {
        total++;
        if (t < s * 1e-4) below++;
        s = t = 0;
      }
    }
  }
  console.log("104, below -40 dB, bands x windows", below, total);
  const scalar = load(process.argv[3]);
  for (const [label, module] of [
    ["simd", wasm],
    ["scalar", scalar],
  ]) {
    const unit = create(48000, 36, true, module);
    const y = play(unit, chord);
    const costs = [];
    for (let j = 0; j < 5; j++) {
      const t = performance.now();
      play(unit, chord);
      costs.push(performance.now() - t);
    }
    console.log(
      "105, mode, error dB, median ms per 188 blocks",
      label,
      error(same, y),
      costs.sort((a, b) => a - b)[2].toFixed(3),
    );
  }
  const workers = [0, 1].map(
    () => new Worker(__filename, { workerData: wasm }),
  );
  try {
    const next = (w) =>
      new Promise((res, rej) => {
        w.once("message", res);
        w.once("error", rej);
      });
    await Promise.all(workers.map(next));
    const keys = [21, 33, 45, 46, 60, 72, 96, 108];
    const start = performance.now(),
      seq = keys.map((k) => energy(trial([k]))),
      mid = performance.now(),
      parallel = [];
    for (let i = 0; i < keys.length; i += 2) {
      const results = workers.map((w, j) => {
        const val = next(w);
        w.postMessage([keys[i + j]]);
        return val;
      });
      parallel.push(...(await Promise.all(results)));
    }
    const end = performance.now();
    assert.deepEqual(seq, parallel);
    console.log(
      "106, 8 independent strikes sequential / two workers ms",
      (mid - start).toFixed(2),
      (end - mid).toFixed(2),
    );
  } finally {
    for (const w of workers) await w.terminate();
  }
  const unit = create(48000),
    { m, out } = unit;
  const before = play(unit, [38]);
  m.event(120, 0, 0);
  for (let i = 0; i < 375; i++) {
    m.render(0, 128);
    assert(out.every((x) => x === 0));
  }
  m.event(1, 38, 87);
  let equal = true;
  for (let i = 0; i < 188; i++) {
    m.render(0, 128);
    for (let j = 0; j < 128; j++)
      equal &&=
        before[128 * i + j] ===
        Math.fround(out[j * 3] + out[j * 3 + 1] + out[j * 3 + 2]);
  }
  assert(equal);
  console.log("107, reset / silent second / wake, exact", equal);
  const none = play(create(48000, 0, true), chord);
  for (const n of [4, 8, 12, 16, 24, 32, 36]) {
    const y = play(create(48000, n, true), chord);
    console.log(
      "108, modes, mix error dB, board increment error dB",
      n,
      error(same, y),
      error(
        same.map((x, i) => x - none[i]),
        y.map((x, i) => x - none[i]),
      ),
    );
  }
  for (const rate of [44100, 48000, 88200, 96000, 176400, 192000]) {
    const y = play(create(rate), [69], 87, Math.ceil(rate / 128));
    let best = 0,
      peak = 0;
    for (let f = 438; f < 442; f += 0.05) {
      let a = 0,
        b = 0;
      for (let i = Math.floor(rate * 0.04); i < rate; i++) {
        const w = (2 * Math.PI * f * i) / rate;
        a += Math.sin(w) * y[i];
        b += Math.cos(w) * y[i];
      }
      if (a * a + b * b > peak) {
        peak = a * a + b * b;
        best = f;
      }
    }
    console.log(
      "109, rate, A4 Hz, rms dBFS",
      rate,
      best.toFixed(2),
      ratio(y.length, energy(y)),
    );
  }
  console.log("110, see stress.cjs");
  m.event(120, 0, 0);
  m.event(64, 0, 127);
  let max = 0,
    last = 0;
  for (let i = 0; i < 22500; i++) {
    if (i % 125 === 0 && i < 18750) {
      const key = 21 + (((i / 125) * 17) % 88);
      m.event(1, key, 120);
    }
    if (i === 18750) {
      m.event(123, 0, 0);
      m.event(64, 0, 0);
    }
    m.render(0, 128);
    for (const x of out) {
      max = Math.max(max, Math.abs(x));
      if (i >= 22125) last = Math.max(last, Math.abs(x));
    }
  }
  assert(max < 1 && last < max);
  console.log("111, 60 s peak, last second peak", max, last);
  for (const k of [38, 63, 93])
    for (const v of [57, 104]) {
      const a = play(create(48000, 36, false), [k], v);
      const b = play(create(48000), [k], v);
      console.log(
        "112, holdout key, velocity, fast/reference error dB",
        k,
        v,
        error(a, b),
      );
    }
}
