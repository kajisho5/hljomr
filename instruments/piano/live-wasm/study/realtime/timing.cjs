// Run unthrottled, no timers, no future notes. Include the cost of submitting events.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const next = process.argv.includes("--300");
const [simd, old] = process.argv
  .slice(2).filter((f) => f !== "--300")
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
  assert(m.grand(full));
  if (m.concert) assert(m.concert(next ? 2097151 : mask));
  if (next && mask) assert(m.radiation(mask));
  if (queue === 6) assert.equal(m.realtime(), 288);
  const a = new Float32Array(m.memory.buffer, p, 384),
    times = new Float64Array(blocks),
    result = new Float32Array(blocks * 384);
  const event = queue ? (...args) => assert(m.queue_key(...args)) : m.event;
  let backlog = 0,
    maxBacklog = 0,
    minimum = 384;
  event(64, 0, 127);
  const cpu = process.cpuUsage();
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
  const { user, system } = process.cpuUsage(cpu);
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
    (user + system) / (1000 * (blocks + 250)),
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

// One position in each round for every variant, including a reference
// rebuild. The warm-up is included only in per-block CPU time.
const series = (next ? [
  ["v27", old, 0, 6],
  ["new250", simd, 0, 6],
  ["live300", simd, 255, 6],
] : [
  ["v26", old, 0, 8],
  ["new200", simd, 0, 8],
  ["fast", simd, 0, 6],
  ["live250", simd, 2097151, 6],
]).filter((row) => row[1]);
console.log(
  "variant,blocks,free_ms,attack_ms,p50_ms,p99_ms,max_ms,mean_ms,late,backlog_ms,reserve_frames,cpu_ms",
);
for (let round = 0; round < series.length * (next ? 2 : 1); round++) {
  const pcm = {};
  for (const row of series) pcm[row[0]] = Buffer.from(run(row, 1500).buffer);
  if (next) {
    if (old) assert(pcm.v27.equals(pcm.new250));
    assert(!pcm.new250.equals(pcm.live300));
  } else {
    if (old) assert(pcm.v26.equals(pcm.new200));
    const d = 12 * (384 - 288);
    assert(pcm.new200.subarray(d).equals(pcm.fast.subarray(0, -d)));
  }
  series.push(series.shift());
}
