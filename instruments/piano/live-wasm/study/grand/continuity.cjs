// Verify the causal FIFO against the ordinary instrument, including
// arbitrary tail lengths, repeated contacts, pedal reversals and reset.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const [build, ref] = process.argv
  .slice(2)
  .map((path) => new WebAssembly.Module(fs.readFileSync(path)));
const full = 1048575;
function take(wasm, rate, mask, clocked, block) {
  const m = new WebAssembly.Instance(wasm).exports;
  const ptr = m.init(rate, 2, 1);
  assert(
    ptr &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(-1, 262143, 36, 1) &&
      m.resonance(full) &&
      m.treble(15) &&
      m.action(0, 0.15, 0.25),
  );
  if (m.grand) assert(m.grand(mask) && !m.grand(full + 1));
  const lag = clocked ? Math.ceil(0.008 * rate) : 0,
    n = Math.round(0.295 * rate) + 11,
    pcm = new Float32Array(3 * (n + lag)),
    view = new Float32Array(m.memory.buffer, ptr, 384);
  const event = clocked ? (...args) => assert(m.queue_key(...args)) : m.event;
  const changes = [
    [0, 1],
    [0.017, 2],
    [0.113, 3],
    [0.134, 4],
    [0.268, 5],
  ].map(([s, k]) => [Math.round(s * rate), k]);
  let minimum = lag;
  for (let t = 0; t < n + lag;) {
    if (t === changes[0]?.[0]) {
      const [, step] = changes.shift();
      if (step === 1) event(64, 0, 127);
      if (step === 2) event(67, 0, 32);
      if (step === 3) event(64, 0, 45);
      if (step === 5) event(64, 0, 0);
      if (step !== 2)
        for (let k = 21; k <= 108; k++) {
          event(0, k, 64);
          if (step === 1 || step === 4)
            event(1, k, step === 1 ? 120 : 1 + ((k * 13) % 127));
        }
    }
    const count = Math.min(
      block,
      n + lag - t,
      (changes[0]?.[0] ?? Infinity) - t,
    );
    if (clocked) minimum = Math.min(minimum, m.perform(count));
    else m.render(0, count);
    pcm.set(view.subarray(0, count * 3), 3 * t);
    t += count;
  }
  assert(pcm.every(Number.isFinite) && pcm.some((x) => x !== 0));
  assert(pcm.subarray(0, 3 * lag).every((x) => x === 0));
  m.event(120, 0, 0);
  for (let i = 0; i < 20; i++) {
    if (clocked) m.perform(128);
    else m.render(0, 128);
    assert(view.every((x) => x === 0));
  }
  assert.equal(m.memory.buffer, view.buffer);
  if (clocked) {
    for (let i = 0; i < 2048; i++) assert(m.queue_key(64, 0, 127));
    assert(!m.queue_key(64, 0, 0));
    m.event(120, 0, 0);
    assert(m.queue_key(64, 0, 0));
  }
  return { data: pcm.subarray(lag * 3), minimum };
}
console.log(
  "rate,delay_frames,first_frame,min_reserve,identical_frames,optimizer_error_db",
);
for (let rate of [44100, 48000, 88200, 96000, 176400, 192000]) {
  const { data: x } = take(build, rate, full, false, 128),
    { data: y, minimum } = take(build, rate, full, true, 97);
  const bytes = (v) => Buffer.from(v.buffer, v.byteOffset, v.byteLength);
  assert(bytes(x).equals(bytes(y)), "clock changed PCM " + rate);
  const old = take(build, rate, 0, false, 128).data;
  if (ref)
    assert(
      bytes(old).equals(bytes(take(ref, rate, 0, false, 97).data)),
      "reference changed " + rate,
    );
  const fast = take(build, rate, 1 << 19, false, 128).data;
  let total = 0,
    error = 0;
  for (let j = 0; j < fast.length; j++) {
    total += old[j] ** 2;
    error += (fast[j] - old[j]) ** 2;
  }
  console.log(
    [
      rate,
      Math.ceil(rate * 0.008),
      Math.floor(x.findIndex((v) => Math.abs(v) > 1e-8) / 3),
      minimum,
      x.length / 3,
      error ? (10 * Math.log10(error / total)).toFixed(3) : "identical",
    ].join(","),
  );
  assert(error / total < 1e-7);
}
