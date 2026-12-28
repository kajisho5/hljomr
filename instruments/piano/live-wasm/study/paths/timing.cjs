// Time actual 128-frame calls, including dispatch. One thread, no output device.
const fs = require("node:fs"), assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const m = new WebAssembly.Instance(wasm).exports;
assert(m.init(48000,2,1) && m.prepare_profile(900) && m.action(0,.15,.25));
assert.equal(m.realtime(),288);
assert(m.queue_key(64,0,127));
const budget=128/48;
console.log("period,phase,blocks,mean_ms,p99_ms,max_ms,over_budget,min_frames");
for (const period of ["first","second","third"]) {
  const spans = new Float64Array(1500), remaining = new Uint32Array(1500);
  for (let i=0; i<spans.length; i++) {
    const start=performance.now();
    if (!(i%50)) {
      if (period!=="first" || i)
        for(let k=21;k<=108;k++) assert(m.queue_key(0,k,64));
      for(let k=21;k<=108;k++) assert(m.queue_key(1,k,120));
    }
    remaining[i]=m.perform(128);
    spans[i]=performance.now()-start;
  }
  for(const [phase,keep] of Object.entries({
    all:()=>true, strike:i=>i%50===0, following:i=>i%50>0&&i%50<16, free:i=>i%50>=16
  })) {
    const a=spans.filter((_,i)=>keep(i)).sort();
    const min=Math.min(...remaining.filter((_,i)=>keep(i)));
    console.log([period,phase,a.length,(a.reduce((x,y)=>x+y)/a.length).toFixed(4),
      a[Math.ceil(.99*a.length)-1].toFixed(4),a.at(-1).toFixed(4),
      a.filter(t=>t>budget).length,min].join(","));
    assert(min>0);
  }
}
