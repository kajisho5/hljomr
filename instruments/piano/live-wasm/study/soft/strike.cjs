// Read tuples [key,velocity,a,b,unused,noteOffBlock]. Stream three radiators.
const fs=require('node:fs'),assert=require('node:assert/strict');
const [path,model,count]=process.argv.slice(2);
const wasm=new WebAssembly.Module(fs.readFileSync(path));
for(const [key,v,a,b,_,off] of JSON.parse(fs.readFileSync(0,"utf8"))){
  const p=new WebAssembly.Instance(wasm).exports, ptr=p.init(48000,2,1);
  assert(ptr && p.prepare_profile(model==='duplex'?1100:+model||1000) && p.action(0,.15,.25));
  const samples=new Float32Array(p.memory.buffer,ptr,384);
  const data=new Float32Array(count*384);
  if(model==='duplex')assert(p.study(511-32));
  p.event(1,key,v);
  if(!+model&&model!=='duplex')assert(p.soft_probe(key,model==='loss'?1:model==='felt'?3:model==='filter'?4:2,a,b));
  for(let i=0;i<count;i++){
    if(i===off)p.event(0,key,64);
    p.render(0,128);
    data.set(samples,i*384);
  }
  assert(data.every(Number.isFinite)&&data.some(Boolean));
  fs.writeFileSync(1,Buffer.from(data.buffer));
}
