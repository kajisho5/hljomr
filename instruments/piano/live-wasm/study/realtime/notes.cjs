const reference = process.argv.includes("--reference");
const fs = require("fs"),
  wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
for (let v of reference ? [38, 76, 115] : [38, 115])
  for (let k of reference
    ? [84, 90, 96, 102, 108, 88, 94, 100, 105]
    : [69, 84, 90, 96, 102, 108]) {
    const m = new WebAssembly.Instance(wasm).exports,
      p = m.init(48000, 2, 1),
      a = new Float32Array(m.memory.buffer, p, 384);
    m.registers(7);
    m.study(511);
    m.horizon(-1, 262143, 36, 1);
    m.resonance(1048575);
    m.action(0, 0.15, 0.25);
    if (
      !m.treble(15) ||
      !m.grand(1048575) ||
      !m.concert(Number(process.argv[3]))
    )
      throw Error("treble mask");
    m.event(1, k, v);
    for (let i = 0; i < (reference ? 450 : 225); i++) {
      m.render(0, 128);
      process.stdout.write(Buffer.from(a.buffer.slice(p, p + 1536)));
    }
  }
