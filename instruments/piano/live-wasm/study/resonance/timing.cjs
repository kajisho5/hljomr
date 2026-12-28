// Measure without access to a future score. Include MIDI dispatch in the budget.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const modules = process.argv
  .slice(2)
  .map((path) => new WebAssembly.Module(fs.readFileSync(path)));
const rate = 48000,
  period = 128000 / rate;
function run(module, mask, blocks) {
  const m = new WebAssembly.Instance(module).exports,
    ptr = m.init(rate, 2, 1);
  assert(
    ptr &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(0xffffffff, 262143, 36, true),
  );
  if (mask) assert(m.resonance(mask));
  const output = new Float32Array(m.memory.buffer, ptr, 384);
  const costs = [],
    result = new Float32Array(384 * blocks);
  let peak = 0,
    deficit = 0,
    reserve = 0,
    late = 0;
  m.event(64, 0, 127);
  for (let b = -250; b < blocks; b++) {
    const t = performance.now();
    if (b % 50 === 0)
      for (let k = 21; k <= 108; k++) {
        m.event(0, k, 64);
        m.event(1, k, 120);
      }
    m.render(0, 128);
    const ms = performance.now() - t;
    if (b < 0) continue;
    costs.push(ms);
    if (ms > period) late++;
    deficit = Math.max(0, deficit + ms - period);
    reserve = Math.max(reserve, deficit);
    result.set(output, b * 384);
  }
  for (const x of result) peak = Math.max(peak, Math.abs(x));
  assert(peak > 0 && Number.isFinite(peak));
  costs.sort((a, b) => a - b);
  const q = (f) => costs[Math.floor(f * blocks)];
  return {
    result,
    ms: [
      q(0.5),
      q(0.99),
      costs.at(-1),
      costs.reduce((a, b) => a + b) / blocks,
      late,
      reserve,
    ].map((n) => +n.toFixed(4)),
  };
}
const blocks = 1500;
console.log("build,mask,p50_ms,p99_ms,max_ms,mean_ms,late,backlog_ms");
let ref;
for (let i = 0; i < modules.length; i++) {
  for (const mask of i === modules.length - 1 && modules.length > 1
    ? [0, 1048575]
    : [0]) {
    const { result, ms } = run(modules[i], mask, blocks);
    if (!mask) {
      if (ref)
        assert(Buffer.from(ref.buffer).equals(Buffer.from(result.buffer)));
      else ref = result;
    }
    console.log([i, mask, ...ms].join(","));
  }
}
