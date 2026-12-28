// Differential test. Random render lengths, closely spaced chords and controls.
// Compare all three radiators before mic or room processing.
const assert = require("node:assert/strict"),
  fs = require("node:fs");
const next = process.argv.includes("--300");
const [build, old] = process.argv
  .slice(2).filter((f) => f !== "--300")
  .map((f) => new WebAssembly.Module(fs.readFileSync(f)));
const full = 1048575,
  all = 0x1fffff;
function take(wasm, rate, mask, live, radiation = false) {
  const core = new WebAssembly.Instance(wasm).exports,
    ptr = core.init(rate, 2, 1);
  assert(
    ptr &&
      core.registers(7) &&
      core.study(511) &&
      core.horizon(-1, 262143, 36, true) &&
      core.resonance(full) &&
      core.treble(15) &&
      core.grand(full) &&
      core.action(0, 0.15, 0.25),
  );
  if (mask !== null)
    assert(
      core.concert?.(mask) && !core.concert(all + 1),
      "no concert profile",
    );
  if (radiation) assert(core.radiation(255) && !core.radiation(256));
  const lag = live ? core.realtime() : 0;
  if (live) assert.equal(lag, Math.ceil(rate * 0.006));
  const view = new Float32Array(core.memory.buffer, ptr, 384),
    len = Math.round(0.251 * rate) + 13;
  const pcm = new Float32Array((len + lag) * 3);
  const event = live ? (...a) => assert(core.queue_key(...a)) : core.event;
  let seed = 20261229;
  const rng = (max) => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed % max;
  };
  const moments = [0, 1, 7, 11, 22, 105, 113, 129, 140, 191, 210].map((t) =>
    Math.round(t * rate * 0.001),
  );
  let reserve = lag;
  for (let t = 0; t < len + lag;) {
    const j = moments.indexOf(t);
    if (j === 0) event(64, 0, 127);
    if (j === 1 || j === 2) event(67, 0, j === 1 ? 80 : 0);
    if (j === 3 || j === 4 || j === 10)
      event(64, 0, j === 3 ? 23 : j === 4 ? 127 : 0);
    if ([0, 5, 6, 7, 8, 9].includes(j))
      for (let k = 21; k <= 108; k++) {
        if ((j === 5 && k > 64) || (j === 6 && k <= 64)) continue;
        event(0, k, 64);
        if (j !== 9) event(1, k, j === 0 ? 120 : 1 + ((k * 37 + j) % 127));
      }
    const n = Math.min(
      live ? 1 + rng(128) : 128,
      len + lag - t,
      (moments.find((a) => a > t) ?? Infinity) - t,
    );
    if (live) reserve = Math.min(reserve, core.perform(n));
    else core.render(0, n);
    pcm.set(view.subarray(0, n * 3), t * 3);
    t += n;
  }
  assert.equal(view.buffer, core.memory.buffer);
  assert(
    pcm.every(Number.isFinite) &&
      pcm.some(Boolean) &&
      pcm.subarray(0, lag * 3).every((v) => v === 0),
  );
  core.event(120, 0, 0);
  if (live) {
    for (let j = 0; j < 18; j++) {
      core.perform(128);
      assert(view.every((v) => v === 0));
    }
  }
  return {
    bytes: Buffer.from(pcm.buffer, 12 * lag),
    first: Math.floor(pcm.findIndex((v) => Math.abs(v) > 1e-8) / 3),
    reserve,
  };
}
console.log("rate,frames,delay,first,min_frames," + (next ? "old250,live300" : "old200,live250"));
for (const rate of [48000, 44100, 88200, 96000, 176400, 192000]) {
  const y = take(build, rate, all, true, next),
    x = take(build, rate, all, false, next);
  assert(x.bytes.equals(y.bytes), "hand path changed PCM at " + rate);
  if (old)
    assert(
      take(old, rate, next ? all : null, false).bytes.equals(
        take(build, rate, next ? all : 0, false).bytes,
      ),
      "previous profile changed at " + rate,
    );
  console.log(
    [
      rate,
      y.bytes.length / 12,
      y.first - x.first,
      y.first,
      y.reserve,
      old ? "identical" : "untested",
      "identical",
    ].join(","),
  );
}
