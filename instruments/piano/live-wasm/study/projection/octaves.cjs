// Energy around the near coincidence of the D6 second partial and D7.
// The octave and directly struck D7 must keep the primary radiation path.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const sr = 48000;
function play(pitch, keys, velocity, mask) {
  const m = new WebAssembly.Instance(wasm).exports;
  const ptr = m.init(sr, 2, 1);
  assert(ptr && m.registers(7) && m.study(511) && m.horizon(-1, 262143, 36, 1));
  assert(m.resonance(1048575) && m.treble(15) && m.grand(1048575));
  assert(m.concert(2097151) && m.action(0, 0.15, 0.25));
  assert(m.radiation(255) && m.voicing(63) && m.afterglow(255));
  assert(m.projection(mask) && m.environment(20, 50, 0, pitch));
  const a = new Float32Array(m.memory.buffer, ptr, 384);
  const out = new Float32Array(9600 * 3);
  for (const k of keys) m.event(1, k, velocity);
  for (let i = 0; i < 75; ++i) {
    m.render(0, 128);
    out.set(a, i * 384);
  }
  assert(out.every(Number.isFinite));
  return out;
}
function peak(out, pitch) {
  // Search +/- 18 Hz around the stretched partial, after hammer contact.
  let best = 0;
  for (let j = -18; j <= 18; ++j) {
    const w = 2 * Math.PI * (2374 * pitch / 440 + j) / sr;
    let x = 0, y = 0;
    for (let i = 0; i < 7200; ++i) {
      const n = 3 * (1920 + i);
      const z = (out[n] + out[n+1] + out[n+2]) * (1 - Math.cos(2*Math.PI*i/7200));
      x += z * Math.cos(w*i);
      y += z * Math.sin(w*i);
    }
    best = Math.max(best, Math.hypot(x,y));
  }
  assert(best > 0);
  return best;
}
console.log("pitch,keys,v,band_change_db,exact");
for (const pitch of [440,442]) for (const keys of [[86],[98],[86,98],[98,86]]) {
  for (const v of [38,76,115]) {
    const a = play(pitch,keys,v,255^12), b = play(pitch,keys,v,255);
    const exact = Buffer.from(a.buffer).equals(Buffer.from(b.buffer));
    const delta = 20 * Math.log10(peak(b,pitch) / peak(a,pitch));
    if (keys.includes(98)) assert(exact);
    else assert(delta < 0);
    console.log([pitch,keys.join("+"),v,delta.toFixed(3),exact].join(","));
  }
}
