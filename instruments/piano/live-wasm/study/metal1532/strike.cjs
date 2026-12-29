// Synthetic, equally spaced repetitions of a single key. No MIDI or audio files.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
for (const [key, velocity, period, mode, extraFrames = 0] of JSON.parse(
  fs.readFileSync(0, "utf8"),
)) {
  const p = new WebAssembly.Instance(wasm).exports;
  const ptr = p.init(48000, 2, 1);
  assert(ptr && p.prepare_profile(mode === "previous" ? 1527 : Number(process.env.PIANO_PROFILE || 1531)));
  if (mode === "projection") assert(p.projection(63));
  if (mode === "rail") assert(p.concert(2097151 ^ (1 << 19)));
  assert(
    p.action(
      mode === "felt" ? -0.7 : 0,
      0,
      mode === "quiet" || mode === "rail" ? 0 : 0.25,
    ),
  );
  const out = new Float32Array(57600 * 3);
  const block = new Float32Array(p.memory.buffer, ptr, 384);
  const events = new Map();
  for (let j = 0; j < 4; j++) {
    events.set(j * (period * 48 + extraFrames), [1, key, velocity]);
    events.set(j * (period * 48 + extraFrames) + 80 * 48, [0, key, 64]);
  }
  let i = 0;
  for (const end of [...events.keys(), 57600]) {
    while (i < end) {
      const n = Math.min(128, end - i);
      p.render(0, n);
      out.set(block.subarray(0, 3 * n), i * 3);
      i += n;
    }
    if (events.has(end)) p.event(...events.get(end));
  }
  assert(out.every(Number.isFinite) && out.some(Boolean));
  fs.writeFileSync(1, Buffer.from(out.buffer));
}
