// Run like-for-like with the same voicing. Capture all samples in memory
// for exact comparison, outside each measured callback. No audio files.
const assert = require("node:assert/strict"),
  fs = require("node:fs");
const spatial = process.argv.includes("--500");
const latest = spatial || process.argv.includes("--450");
const versions = process.argv
  .slice(2)
  .filter((f) => f !== "--450" && f !== "--500")
  .map((file, i) => [
    spatial ? (i ? "new" : "old") : latest ? (i ? "rows" : "old") : i ? "grouped" : "single",
    new WebAssembly.Module(fs.readFileSync(file)),
  ]);
assert.equal(versions.length, 2);
const rate = 48000,
  blocks = 1500,
  deadline = 128000 / rate;
function run([name, wasm], round) {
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
      m.radiation(255) &&
      m.voicing(63) &&
      (!latest || m.afterglow(255)) &&
      (!spatial || m.projection(255)) &&
      m.action(0, 0.15, 0.25) &&
      m.realtime() === 288,
  );
  const samples = new Float32Array(m.memory.buffer, ptr, 384);
  const out = new Float32Array(blocks * 384);
  const times = new Float64Array(blocks);
  assert(m.queue_key(64, 0, 127));
  let cpu, minimum;
  for (let b = -250; b < blocks; b++) {
    if (!b) cpu = process.cpuUsage();
    const t = performance.now();
    if (b % 50 === 0) {
      if (b > -250)
        for (let k = 21; k <= 108; k++) assert(m.queue_key(0, k, 64));
      for (let k = 21; k <= 108; k++) assert(m.queue_key(1, k, 120));
    }
    minimum = m.perform(128);
    if (b >= 0) {
      times[b] = performance.now() - t;
      out.set(samples, 384 * b);
    }
  }
  const { user, system } = process.cpuUsage(cpu);
  assert(out.every(Number.isFinite) && out.some(Boolean));
  const phase = Array.from(
    { length: 50 },
    (_, i) => times.filter((_, b) => b % 50 === i).sort()[blocks / 100],
  );
  times.sort();
  const avg = (x) => x.reduce((a, b) => a + b, 0) / x.length;
  console.log(
    [
      round,
      name,
      avg(phase.slice(16)),
      Math.max(...phase.slice(0, 12)),
      avg(times),
      times[Math.floor(blocks * 0.99)],
      times.filter((t) => t > deadline).length,
      (user + system) / blocks / 1000,
      minimum,
    ]
      .map((x) => (typeof x === "number" ? +x.toFixed(4) : x))
      .join(","),
  );
  return Buffer.from(out.buffer);
}
console.log(
  "round,variant,free_ms,attack_ms,mean_ms,p99_ms,over_budget,cpu_ms,min_frames",
);
for (let i = 1; i <= 6; i++) {
  const a = run(versions[0], i),
    b = run(versions[1], i);
  assert(a.equals(b));
  versions.reverse();
}
