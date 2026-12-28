// No disk audio. Stream 1.2 s per isolated note, 48 kHz, three radiators.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const ix=process.argv.indexOf("--paths");
const paths=ix<0?0:Number(process.argv.splice(ix,2)[1]);
const balance = process.argv.includes("--801");
const [file, mask, ...notes] = process.argv.slice(2).filter(f=>f!=="--801");
const wasm = new WebAssembly.Module(fs.readFileSync(file));
for (const note of notes) {
  const [key, v] = note.split("/").map(Number);
  const m = new WebAssembly.Instance(wasm).exports;
  const p = m.init(48000, 2, 1);
  assert(p);
  if (balance && +mask===63 && (paths===63 || paths===0) && m.prepare_profile) {
    assert(m.prepare_profile(paths ? 900 : 801) && m.action(0,0.15,0.25));
  } else {
    assert(m.registers(7) && m.study(511) && m.horizon(-1, 262143, 36, 1));
    assert(m.resonance(1048575) && m.treble(15) && m.grand(1048575));
    assert(m.concert(2097151) && m.action(0, 0.15, 0.25));
    assert(m.radiation(255));
    assert(m.voicing(63) && m.afterglow(255));
    assert(m.projection(255));
    if (+mask) assert(m.reduction(+mask));
    if (balance) assert(m.balance(1));
    if(paths)assert(m.paths(paths));
  }
  const a = new Float32Array(m.memory.buffer, p, 384);
  const out = new Float32Array(450 * 384);
  m.event(1, key, v);
  for (let i = 0; i < 450; i++) {
    m.render(0, 128);
    out.set(a, i * 384);
  }
  assert(out.every(Number.isFinite));
  fs.writeFileSync(1, Buffer.from(out.buffer));
}
