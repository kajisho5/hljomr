// Private numeric event cache. No score data belongs in the repository.
const fs=require('fs'),vm=require('vm')
const read=vm.runInNewContext(fs.readFileSync(process.argv[2],'utf8')+'\nreadMidi')
const base=process.argv[3]
for(const filename of fs.readdirSync(base).filter(s=>s.endsWith('.mid'))){
  const data=fs.readFileSync(base+'/'+filename)
  const {events}=read(data.buffer.slice(data.byteOffset,data.byteOffset+data.length))
  const out=new Uint32Array(events.length*4)
  events.forEach((e,i)=>out.set(e,4*i))
  fs.writeFileSync(base+'/'+filename.replace('.mid','.bin'),new Uint8Array(out.buffer))
}
