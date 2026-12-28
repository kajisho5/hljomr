// Adjacent semitones between the measured notes. Use the same arrival
// window and the three-radiator sum for both profiles. No audio export.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
console.log("model,key,v,rms_db,peak,change_db");
for (const mask of [0, 255]) {
  for (const v of [38, 115]) {
    let previous;
    for (let k = 21; k <= 108; k++) {
      const m = new WebAssembly.Instance(wasm).exports;
      const p = m.init(48000, 2, 1);
      assert(
        p && m.registers(7) && m.study(511) && m.horizon(-1, 262143, 36, 1),
      );
      assert(m.resonance(1048575) && m.treble(15) && m.grand(1048575));
      assert(m.concert(2097151) && m.action(0, 0.15, 0.25));
      assert(m.radiation(255) && m.voicing(63) && m.afterglow(255) && m.projection(mask));
      const a = new Float32Array(m.memory.buffer, p, 384);
      m.event(1, k, v);
      let peak = 0,
        power = 0;
      for (let b = 0; b < 75; b++) {
        m.render(0, 128);
        for (let i = 0; i < 384; i += 3) {
          const x = a[i] + a[i + 1] + a[i + 2];
          peak = Math.max(Math.abs(x), peak);
          if (b >= 12) power += x * x;
        }
      }
      const level = 10 * Math.log10(power / (63 * 128));
      assert(Number.isFinite(level) && peak > 0 && Number.isFinite(peak));
      console.log(
        [
          mask ? 500 : 450,
          k,
          v,
          level.toFixed(3),
          peak.toPrecision(6),
          previous === undefined ? "" : (level - previous).toFixed(3),
        ].join(","),
      );
      previous = level;
    }
  }
}
