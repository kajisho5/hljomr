// Compare the actual hand clock against a causal direct traversal. Short
// calls never enter the four-key kernel. No test audio or golden file.
const assert = require("node:assert/strict"),
  fs = require("node:fs");
const refined = process.argv.includes("--1750");
const exact = refined || process.argv.includes("--1531");
const even = exact || process.argv.includes("--1527");
const high = even || process.argv.includes("--1524");
const registers = high || process.argv.includes("--1518");
const band = registers || process.argv.includes("--1512");
const c5 = band || process.argv.includes("--1509");
const scale = c5 || process.argv.includes("--1500");
const material = scale || process.argv.includes("--1400");
const phase = material || process.argv.includes("--1300");
const frame = phase || process.argv.includes("--1200");
const soft = frame || process.argv.includes("--1100");
const decay = soft || process.argv.includes("--1000");
const paths = decay || process.argv.includes("--900");
const balanced = paths || process.argv.includes("--801");
const reduced = balanced || process.argv.includes("--800");
const spatial = reduced || process.argv.includes("--500");
const latest = spatial || process.argv.includes("--450");
const [current, prior] = process.argv
  .slice(2)
  .filter((f) => f !== "--450" && f !== "--500" && f !== "--800" && f !== "--801" && f !== "--900" && f !== "--1000" && f !== "--1100" && f !== "--1200" && f !== "--1300" && f !== "--1400" && f !== "--1500" && f !== "--1509" && f !== "--1512" && f !== "--1518" && f !== "--1524" && f !== "--1527" && f !== "--1531" && f !== "--1750")
  .map((f) => new WebAssembly.Module(fs.readFileSync(f)));
function source(wasm, rate, voice) {
  const m = new WebAssembly.Instance(wasm).exports;
  const ptr = m.init(rate, 2, 1);
  assert(
    ptr &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(-1, 262143, 36, 1) &&
      m.resonance(1048575) &&
      m.treble(15) &&
      m.grand(1048575) &&
      m.concert(2097151) &&
      m.radiation(255),
  );
  if (voice) assert(m.voicing(voice) && !m.voicing(64));
  if (spatial || (latest && wasm === current && voice))
    assert(m.afterglow(255) && !m.afterglow(256));
  if (reduced || (spatial && voice)) assert(m.projection(255) && !m.projection(256));
  if (balanced || (reduced && voice)) assert(m.reduction(63) && !m.reduction(64));
  if (latest && !voice) assert(m.voicing(63));
  if (paths || (balanced && voice)) assert(m.balance(1) && !m.balance(2));
  if (decay || (paths && voice)) assert(m.paths(63) && !m.paths(64));
  if (soft || (decay && voice)) assert(m.decay(3) && !m.decay(4));
  if (frame || (soft && voice)) assert(m.soft_tone(1) && !m.soft_tone(2));
  if (phase || (frame && voice)) assert(m.frame(7) && !m.frame(8));
  if (material || (phase && voice)) assert(m.phase(1) && !m.phase(2));
  if(scale || (material && voice)) assert(m.material(1) && !m.material(2));
  if(c5 || (scale && voice)) assert(m.scale_voice(1) && !m.scale_voice(2));
  if(registers || (c5 && voice)) assert(m.c5_voice(band?2:1) && !m.c5_voice(5));
  if(high || (registers && voice)) assert(m.register_voice(refined ? (voice ? 234 : 233) : exact ? (voice ? 233 : 232) : even ? (voice ? 232 : 231) : high && voice ? 231 : 7) && !m.register_voice(8));
  assert(m.environment(22, 60, 4, 442) && m.action(0, 0.15, 0.25));
  return { m, view: new Float32Array(m.memory.buffer, ptr, 384) };
}
function play(wasm, rate, voice, live) {
  const { m, view } = source(wasm, rate, voice);
  const lag = live ? m.realtime() : 0;
  if (live) assert.equal(lag, Math.ceil(rate * 0.006));
  const end = Math.ceil(0.39 * rate) + 31;
  const out = new Float32Array((end + lag) * 3);
  const event = live ? (...args) => assert(m.queue_key(...args)) : m.event;
  let pos = 0,
    block = 0,
    min = lag;
  for (const [ms, op] of [
    [0, 1],
    [87, 2],
    [122, 3],
    [133, 1],
    [225, 4],
    [266, 1],
    [327, 5],
    [350, 6],
    [Infinity, 0],
  ]) {
    const at = Math.min(Math.round((rate * ms) / 1000), end + lag);
    while (pos < at) {
      const n = Math.min(
        at - pos,
        live ? [128, 97, 128, 1, 64, 128, 111][block++ % 7] : 23,
      );
      if (live) min = m.perform(n);
      else m.render(0, n);
      out.set(view.subarray(0, 3 * n), pos * 3);
      pos += n;
    }
    if (op === 1) {
      event(64, 0, 127);
      for (let k = 21; k <= 108; k++) event(0, k, 64);
      for (let k = 21; k <= 108; k++)
        event(1, k, ms === 0 ? 120 : 30 + ((k * 37 + ms) % 98));
    } else if (op === 2) event(67, 0, 75);
    else if (op === 3) event(67, 0, 0);
    else if (op === 4) {
      event(64, 0, 27);
      for (let k = 21; k <= 108; k += 2) event(0, k, 119);
    } else if (op === 5) event(1, 94, 48);
    else if (op === 6) for (let k = 21; k <= 108; k++) event(0, k, 32);
  }
  assert(out.every(Number.isFinite) && out.some(Boolean));
  assert.equal(view.buffer, m.memory.buffer);
  assert(out.subarray(0, lag * 3).every((x) => x === 0));
  m.event(120, 0, 0);
  for (let i = 0; i < 16; i++) {
    m.perform(128);
    assert(view.every((x) => x === 0));
  }
  return {
    bytes: Buffer.from(out.buffer, lag * 12),
    first: Math.floor(out.findIndex((x) => x !== 0) / 3),
    lag,
    min,
  };
}
const model = refined ? 1750 : exact ? 1531 : even ? 1527 : high ? 1524 : registers ? 1518 : band ? 1512 : c5 ? 1509 : scale ? 1500 : material ? 1400 : phase ? 1300 : frame ? 1200 : soft ? 1100 : decay ? 1000 : paths ? 900 : balanced ? 801 : reduced ? 800 : spatial ? 500 : latest ? 450 : 400;
const previous = refined ? 1531 : exact ? 1527 : even ? 1524 : high ? 1518 : registers ? 1512 : c5 ? 1500 : scale ? 1400 : material ? 1300 : phase ? 1200 : frame ? 1100 : soft ? 1000 : decay ? 900 : paths ? 801 : balanced ? 800 : reduced ? 500 : model - 50;
console.log(`rate,frames,lag,first,minimum,exact${model},exact${previous}`);
for (const rate of [44100, 48000, 88200, 96000, 176400, 192000]) {
  const now = play(current, rate, 63, true),
    ref = play(current, rate, 63, false);
  assert(now.bytes.equals(ref.bytes), model + " failed at " + rate);
  if (prior)
    assert(
      play(current, rate, 0, true).bytes.equals(
        play(prior, rate, 0, true).bytes,
      ),
      previous + " failed at " + rate,
    );
  console.log(
    [
      rate,
      now.bytes.length / 12,
      now.lag,
      now.first,
      now.min,
      true,
      prior ? true : "",
    ].join(","),
  );
}
