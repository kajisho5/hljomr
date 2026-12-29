const fs = require("node:fs"),
  vm = require("node:vm"),
  assert = require("node:assert/strict");
// Local analysis only. The private listening room supplies its parser and library.
// Neither MIDI events nor audio are written to disk or printed.
const [directory, track] = process.argv.slice(2);
const src = (k) => fs.readFileSync(directory + "/" + k + ".js", "utf8");
const data = vm.runInNewContext(
  src("midi") +
    "\n;" +
    src("scores") +
    "\n;readMidi(Uint8Array.from(atob(scores[track]), c=>c.charCodeAt(0)).buffer)",
  { atob, track },
);
const high = data.events.filter((e) => e[1] === 1 && e[2] >= 84);
const velocities = high.map((e) => e[3]).sort((a, b) => a - b);
const gaps = [],
  last = new Map();
for (const [t, , k] of high) {
  if (last.has(k)) gaps.push((t - last.get(k)) / 48);
  last.set(k, t);
}
console.log(
  JSON.stringify({
    notes: data.notes,
    high: high.length,
    medianVelocity: velocities[Math.floor(velocities.length / 2)],
    strong: velocities.filter((v) => v >= 100).length,
    short: gaps.filter((t) => t <= 250).length,
  }),
);
const p = new WebAssembly.Instance(
  new WebAssembly.Module(fs.readFileSync(process.argv[5] || directory + "/horizon.wasm")),
).exports;
const ptr = p.init(48000, 2, 1);
assert(ptr && p.prepare_profile(Number(process.argv[4] || 1531)) && p.action(0, 0, 0.25));
const samp = new Float32Array(p.memory.buffer, ptr, 384);
const probes = [87, 99].map((k) => {
  const n = 2400,
    cos = [],
    sin = [],
    f = 440 * 2 ** ((k - 69) / 12);
  for (let i = 0; i < n; i++) {
    const a = (2 * Math.PI * f * i) / 48000,
      w = (1 - Math.cos((2 * Math.PI * i) / n)) / n;
    cos.push(w * Math.cos(a));
    sin.push(w * Math.sin(a));
  }
  return { k, n, cos, sin, f, prev: -Infinity, rows: [] };
});
let first = 0;
function block(end) {
  while (first < end) {
    const n = Math.min(128, end - first);
    p.render(0, n);
    for (const q of probes) {
      if (first - q.prev >= q.n) continue;
      for (let i = 0; i < n && first + i - q.prev < q.n; i++) {
        for (let c = 0; c < 3; c++) {
          const x = samp[i * 3 + c];
          q.live[2 * c] += x * q.cos[first + i - q.prev];
          q.live[2 * c + 1] += x * q.sin[first + i - q.prev];
        }
      }
    }
    first += n;
  }
}
for (let [t, m, k, v] of data.events) {
  block(t);
  if (m === 1) {
    for (const q of probes)
      if (q.k === k) {
        const diff = t - q.prev;
        q.live = new Float64Array(6);
        q.rows.push({
          v,
          gap: diff / 48,
          phase: Math.cos((2 * Math.PI * q.f * diff) / 48000),
          amp: q.live,
        });
        q.prev = t;
      }
  }
  p.event(m, k, v);
}
block(data.frames);
function stats(group) {
  if (!group.length) return [0];
  const vals = group
    .map((r) => 10 * Math.log10(r.amp.reduce((a, v) => a + v * v, 0)))
    .sort((a, b) => a - b);
  return [
    vals.length,
    ...[0.25, 0.5, 0.75].map(
      (q) => +vals[Math.floor((vals.length - 1) * q)]?.toFixed(2),
    ),
  ];
}
for (const q of probes) {
  const vs = q.rows.filter((r) => r.v >= 60 && r.v <= 84);
  const fast = vs.filter((r) => r.gap <= 250);
  console.log(
    q.k,
    JSON.stringify({
      all: stats(q.rows),
      medium: stats(vs),
      loud: stats(q.rows.filter((r) => r.v >= 100)),
      fast: stats(fast),
      long: stats(vs.filter((r) => r.gap > 500)),
      plus: stats(fast.filter((r) => r.phase > 0.5)),
      minus: stats(fast.filter((r) => r.phase < -0.5)),
    }),
  );
}
