// Reference and candidate produce interleaved float32 samples on stdout.
// Inputs are rate, model, key, velocity, block count and climate switch.
const fs = require("node:fs"), assert = require("node:assert/strict");
const [file, mode, cases] = process.argv.slice(2);
const moduleData = new WebAssembly.Module(fs.readFileSync(file));
let total = 0, setup = 0, n = 0;
for (const line of fs.readFileSync(cases,"utf8").trim().split("\n")) {
  if (!line) continue;
  const [rate,id,key,v,count,climate] = line.split(",").map(Number);
  if (![801,900].includes(id) || !(key>=21 && key<=108 && v>=1 && v<=127 &&
      count>0 && count<=500 && Number.isInteger(count))) process.exit(2);
  const start = performance.now();
  const m = new WebAssembly.Instance(moduleData).exports;
  const p = m.init(rate,2,1);
  if (!p) process.exit(2);
  const before = performance.now();
  if (mode === "serial") {
    assert(m.registers(7) && m.study(511) && m.horizon(-1,262143,36,1));
    assert(m.resonance(1048575) && m.treble(15) && m.grand(1048575));
    assert(m.concert(2097151) && m.radiation(255) && m.voicing(63));
    assert(m.afterglow(255) && m.projection(255) && m.reduction(63));
    assert(m.balance(1) && m.paths(id===900?63:0));
  } else {
    assert(m.prepare_profile(mode==="broken"?801:id));
  }
  setup += performance.now()-before;
  assert(m.hall(0.6,12,0.35,0.7) && m.action(0,0.15,0.25));
  if (climate) assert(m.environment(23,65,3,442));
  m.event(1,key,v);
  const data = Buffer.alloc(1536*count);
  for (let j=0; j<count; j++) {
    m.render(0,128);
    Buffer.from(m.memory.buffer,p,1536).copy(data,1536*j);
  }
  total += performance.now()-start;
  n++;
  fs.writeFileSync(1,data);
}
if (process.env.MEASURE) console.error({n,setup,total});
