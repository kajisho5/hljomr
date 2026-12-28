// Run unthrottled, no timers, no future notes. Include the cost of submitting events.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const [simd, old, scalar] = process.argv
  .slice(2)
  .map((f) => new WebAssembly.Module(fs.readFileSync(f)));
const rate = 48000,
  period = 128000 / rate,
  full = 1048575;
function run([name, wasm, mask, queue], blocks) {
  const m = new WebAssembly.Instance(wasm).exports,
    p = m.init(rate, 2, 1);
  assert(
    p &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(-1, 262143, 36, 1) &&
      m.resonance(full) &&
      m.treble(15) &&
      m.action(0, 0.15, 0.25),
  );
  if (m.grand) assert(m.grand(mask));
  const a = new Float32Array(m.memory.buffer, p, 384),
    times = new Float64Array(blocks),
    result = new Float32Array(blocks * 384);
  const event = queue ? (...args) => assert(m.queue_key(...args)) : m.event;
  let backlog = 0,
    maxBacklog = 0,
    minimum = 384;
  event(64, 0, 127);
  for (let b = -250; b < blocks; b++) {
    const t = performance.now();
    if (b % 50 === 0)
      for (let k = 21; k <= 108; k++) {
        event(0, k, 64);
        event(1, k, 120);
      }
    if (queue) minimum = m.perform(128);
    else m.render(0, 128);
    const elapsed = performance.now() - t;
    if (b < 0) continue;
    times[b] = elapsed;
    backlog = Math.max(0, backlog + elapsed - period);
    maxBacklog = Math.max(maxBacklog, backlog);
    result.set(a, b * 384);
  }
  assert(result.every(Number.isFinite) && result.some((x) => x !== 0));
  const phase = (i) =>
    times.filter((_, j) => j % 50 === i).sort()[blocks / 100];
  const free = phase(30),
    peak = Math.max(...Array.from({ length: 12 }, (_, i) => phase(i)));
  times.sort();
  const metrics = [
    free,
    peak,
    times[blocks / 2],
    times[blocks * 0.99],
    times.at(-1),
    times.reduce((a, b) => a + b) / blocks,
    times.filter((x) => x > period).length,
    maxBacklog,
    queue ? minimum : "",
  ];
  console.log(
    [
      name,
      blocks,
      ...metrics.map((x) => (typeof x === "number" ? +x.toFixed(4) : x)),
    ].join(","),
  );
  return result;
}
const series = [
  ["old160", old, 0],
  ["same160", simd, 0],
  ["fast160", simd, 1 << 19],
  ["direct200", simd, full],
  ["live200", simd, full, true],
  ["scalar200", scalar, full, true],
].filter((r) => r[1]);
console.log(
  "build,blocks,free_ms,peak_phase_ms,p50_ms,p99_ms,max_ms,mean_ms,late,backlog_ms,min_frames",
);
for (let i = 0; i < 3; i++) {
  const pcm = {};
  for (const row of series) pcm[row[0]] = run(row, 1500);
  if (pcm.old160)
    assert(
      Buffer.from(pcm.same160.buffer).equals(Buffer.from(pcm.old160.buffer)),
    );
  const trim = 384 * 3;
  assert(
    Buffer.from(pcm.direct200.buffer)
      .subarray(0, -4 * trim)
      .equals(Buffer.from(pcm.live200.buffer).subarray(4 * trim)),
  );
  series.push(...series.splice(0, 2));
}
