// Read tuples [key,velocity,loss,split,gain,noteOffBlock,pedal?,pitch?]. Stream three radiators.
const fs=require('node:fs'),assert=require('node:assert/strict');
const [path,model,count]=process.argv.slice(2);
const switches = new Map([
  ["noThird", ["study", 509]],
  ["spacing", ["fundamental_spacing_probe"]],
  ["materialTrial", ["material_probe"]],
  ["fixed", ["c5_voice",3]],
  ["bridge", ["c5_voice",2]],
  ["variable", ["c5_voice",4]],
  ["voiceTrial", ["c5_probe"]],
  ["noMiddle", ["paths", 61]],
  ["noThirdTrim", ["afterglow", 191]],
  ["noSecondTrim", ["afterglow", 254]],
  ["noQuiet", ["afterglow", 251]],
]);
const bands = new Map([["pickupBand",2], ["bridgeBand",1], ["pilot",15], ["wide",23], ["cross",39], ["ring",71], ["body",135], ["joint",239], ["strong",247], ["light",224]]);
const profile = model==="continuityProbe" ? 1524 : (model==="tailSpacing" || bands.has(model)) ? 1512 :
  model==="probe" ? 900 : model==="no64" || switches.has(model) ? 1500 : +model;
const wasm=new WebAssembly.Module(fs.readFileSync(path));
for(const [key,v,loss,split,gain,off,pedal=0,pitch=0] of JSON.parse(fs.readFileSync(0,"utf8"))){
  const p=new WebAssembly.Instance(wasm).exports, ptr=p.init(48000,2,1);
  assert(ptr && p.prepare_profile(profile) && p.action(0,.15,.25));
  if(bands.has(model))assert(p.register_voice(bands.get(model)));
  if(model==="tailSpacing")assert(p.fundamental_spacing_probe(key,split));
  if (switches.has(model)) {
    const [method, mask] = switches.get(model);
    if(model==="materialTrial") assert(p.material_probe(key, loss, gain));
    else if(model==="voiceTrial") assert(p.c5_probe(loss,split,gain));
    else assert(model==="spacing" ? p[method](key,split) : p[method](mask));
  }
  if(model==='no64')assert(p.horizon(0xffffffff,0x3ffff,0,1));
  if(model==='probe')assert(p.decay_probe(loss,split,gain));
  const samples=new Float32Array(p.memory.buffer,ptr,384);
  const data=new Float32Array(count*384);
  if (pedal) p.event(64,0,pedal);
  if(pitch) assert(p.environment(20,50,0,pitch));
  p.event(1,key,v);
  if(model==="continuityProbe" && gain!==1)assert(p.soft_probe(key,2,gain,1));
  for(let i=0;i<count;i++){
    if(i===off)p.event(0,key,64);
    p.render(0,128);
    data.set(samples,i*384);
  }
  assert(data.every(Number.isFinite)&&data.some(Boolean));
  fs.writeFileSync(1,Buffer.from(data.buffer));
}
