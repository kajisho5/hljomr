// Squared modal speeds of the unstruck key, sampled once per block.
const assert = require("node:assert/strict"),
  fs = require("node:fs");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
console.log("id,source,receiver,v,mask,held,early_db,late_db");
let id = 1172;
for (const [key, receiver] of [
  [45, 57],
  [57, 69],
  [66, 78],
  [74, 86],
])
  for (const v of [38, 115]) {
    id++;
    for (const mask of [0, 1, 2, 3, 4, 7])
      for (const held of [0, 1]) {
        const p = new WebAssembly.Instance(wasm).exports;
        assert(
          p.init(48000, 2, 1) &&
            p.prepare_profile(1200) &&
            p.action(0, 0.15, 0.25) &&
            p.frame(mask),
        );
        if (held) assert(p.hold_receiver(receiver));
        p.event(1, key, v);
        const bins = [0, 0];
        for (let i = 0; i < 375; i++) {
          p.render(0, 128);
          if (i < 75 || i >= 300)
            bins[+(i >= 300)] += p.receiver_motion(receiver);
        }
        assert(bins.every((x) => Number.isFinite(x) && x > 0));
        console.log(
          [
            id,
            key,
            receiver,
            v,
            mask,
            held,
            ...bins.map((x) => (10 * Math.log10(x / 75)).toFixed(6)),
          ].join(","),
        );
      }
  }
