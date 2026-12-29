// Compare every interleaved sample. Only measurements leave this process.
const fs = require("node:fs"), assert = require("node:assert/strict");
const refined = process.argv.includes("--1750");
const exact = refined || process.argv.includes("--1531");
const even = exact || process.argv.includes("--1527");
const high = even || process.argv.includes("--1524");
const registers = high || process.argv.includes("--1518");
const band = registers || process.argv.includes("--1512");
const c5 = band || process.argv.includes("--1509");
const scale = c5 || process.argv.includes("--1500");
const winding = process.argv.includes("--1410");
const material = scale || winding || process.argv.includes("--1400");
const phase = material || process.argv.includes("--1300");
const frame = phase || process.argv.includes("--1200");
const soft = frame || process.argv.includes("--1100");
const decay = soft || process.argv.includes("--1000");
const paths = decay || process.argv.includes("--900");
const balanced = paths || process.argv.includes("--801");
const [current, prior] = process.argv.slice(2).filter(f=>f!=="--801" && f!=="--900" && f!=="--1000" && f!=="--1100" && f!=="--1200" && f!=="--1300" && f!=="--1400"&&f!=="--1410"&&f!=="--1500"&&f!=="--1509"&&f!=="--1512"&&f!=="--1518"&&f!=="--1524"&&f!=="--1527"&&f!=="--1531"&&f!=="--1750").map(p=>new WebAssembly.Module(fs.readFileSync(p)));
function source(wasm) {
  const m = new WebAssembly.Instance(wasm).exports;
  const p = m.init(48000, 2, 1);
  assert(p && m.registers(7) && m.study(511) && m.horizon(-1,262143,36,1));
  assert(m.resonance(1048575) && m.treble(15) && m.grand(1048575));
  assert(m.concert(2097151) && m.action(0,.15,.25) && m.radiation(255));
  assert(m.voicing(63) && m.afterglow(255) && m.projection(255));
  assert(m.reduction(63) && !m.reduction(64));
  if(balanced) assert(m.balance(1) && !m.balance(2));
  if(paths) assert(m.paths(63) && !m.paths(64));
  if(decay) assert(m.decay(3) && !m.decay(4));
  if(soft) assert(m.soft_tone(1) && !m.soft_tone(2));
  if(frame) assert(m.frame(7) && !m.frame(8));
  if(phase) assert(m.phase(1) && !m.phase(2));
  if(material) assert(m.material(1) && !m.material(2));
  if(winding) assert(m.winding_trim(1) && !m.winding_trim(2));
  if(scale) assert(m.scale_voice(1) && !m.scale_voice(2));
  if(c5) assert(m.c5_voice(band?2:1) && !m.c5_voice(5));
  if(registers) assert(m.register_voice(refined ? 234 : exact ? 233 : even ? 232 : high ? 231 : 7) && !m.register_voice(8));
  return [m, new Float32Array(m.memory.buffer,p,384)];
}
const keys=Array.from({length:88},(_,i)=>21+i);
function burst(wasm,period,v) {
  const [m,y]=source(wasm);
  assert.equal(m.realtime(),288);
  assert(m.queue_key(64,0,127));
  const n=400, out=new Float32Array(n*384), times=[];
  let min=Infinity,cpu;
  for(let i=-2*period;i<n;i++) {
    if(!i)cpu=process.cpuUsage();
    const start=performance.now();
    if(i%period===0){
      if(i>-2*period) for(const k of keys)assert(m.queue_key(0,k,64));
      for(const k of keys)assert(m.queue_key(1,k,v));
    }
    const lead=m.perform(128);
    if(i>=0){
      times.push(performance.now()-start);
      min=Math.min(min,lead);
      out.set(y,384*i);
    }
  }
  const usage=process.cpuUsage(cpu);
  assert(out.every(Number.isFinite) && out.some(Boolean));
  times.sort((a,b)=>a-b);
  return {out,metrics:[times.reduce((a,b)=>a+b)/n,(usage.user+usage.system)*.001/n,
    times[Math.ceil(.99*n)-1],times.filter(x=>x>128/48).length,min].map(t=>+t.toFixed(5))};
}
function play(seq, pedal, block) {
  const [m,y]=source(current), out=new Float32Array(24000*3);
  let pos=0;
  function until(to) {
    while(pos<to) {
      const n=Math.min(block,to-pos);
      m.render(0,n);
      out.set(y.subarray(0,3*n),pos*3);
      pos+=n;
    }
  }
  const notes=[[21,28,35],[60,64,67,72],[86,98],[84,91,92,108],keys][seq];
  const [cc,amount]=[[64,0],[64,57],[64,127],[66,127],[67,127]][pedal];
  if(cc!==66)m.event(cc,0,amount);
  for(const k of notes)m.event(1,k,38);
  until(4117);
  if(cc===66)m.event(cc,0,amount);
  for(const k of notes)m.event(0,k,32);
  until(6503);
  for(const k of notes)m.event(1,k,115);
  until(13003);
  for(const k of notes)m.event(0,k,110);
  until(15407);
  m.event(cc,0,0);
  until(24000);
  assert.equal(y.buffer,m.memory.buffer);
  m.event(120,0,0);
  for(let i=0;i<12;i++){m.render(0,128);assert(y.every(x=>x===0));}
  assert(out.every(Number.isFinite)&&out.some(Boolean));
  return out;
}
if(process.env.PIANO_BURST_ONLY==="1"){
  const {metrics}=burst(current,38,120);
  console.log([refined?1750:1531,...metrics].join(","));
  assert(exact && metrics[4]>0);
  process.exit(0);
}
if(prior){
  console.log("id,period_blocks,velocity,model,mean_ms,cpu_ms,p99_ms,over,min_frames,exact");
  // Alternate order and exercise five retrigger periods at five velocities.
  let id=726;
  for(const period of [38,44,50,56,62]) for(const v of [38,64,90,115,120]){
    const pairs=[[prior,"before"],[current,"after"]];
    if(id%2)pairs.reverse();
    const [a,b]=pairs.map(([wasm,label])=>{
      const result=burst(wasm,period,v);
      return {...result,label};
    });
    assert(Buffer.from(a.out.buffer).equals(Buffer.from(b.out.buffer)));
    for(const x of [a,b])console.log([id,period,v,x.label,...x.metrics,true].join(","));
    id++;
  }
}else{
  console.log("id,pattern,pedal,peak,release_rms,exact,panic_zero");
  for(let i=0;i<5;i++)for(let j=0;j<5;j++){
    const x=play(i,j,128),y=play(i,j,23);
    assert(Buffer.from(x.buffer).equals(Buffer.from(y.buffer)));
    const tail=x.subarray(3*20000);
    console.log([751+i*5+j,["low","chord","octave","high","all"][i],
      ["none","half","sustain","sostenuto","soft"][j],
      x.reduce((p,v)=>Math.max(p,Math.abs(v)),0).toFixed(7),
      Math.sqrt(tail.reduce((s,v)=>s+v*v,0)/tail.length).toFixed(8),true,true].join(","));
  }
}
// The 38-block cycle used to consume the entire 6 ms reserve after a
// few retriggers. Test sustained pressure even without the timing pair.
if (!prior) {
  const fast = burst(current,38,120);
  assert(fast.metrics[4] > 0, "exhausted 38-block reserve");
}
