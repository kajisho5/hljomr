// できた dist/ を、ブラウザなしで確かめる：node site/build.js && node site/test.js
const fs=require('fs'),path=require('path'),assert=require('assert'),vm=require('vm'),D=path.join(__dirname,'dist');
const bytes=fs.readFileSync(path.join(D,'engine.wasm')),list=JSON.parse(fs.readFileSync(path.join(D,'instruments.json'))),x=new WebAssembly.Instance(new WebAssembly.Module(bytes),{}).exports;
const Voice=vm.runInNewContext(fs.readFileSync(path.join(D,'voice.js'),'utf8')+';Voice',{WebAssembly,Float32Array,Set,Math});
assert.equal(new Set(list.map(o=>o.doi)).size,100);assert(list.every(o=>/^10\.5281\/zenodo\.\d+$/.test(o.doi)));
const words=t=>{const a=new TextEncoder().encode(t),p=x.words(a.length);new Uint8Array(x.memory.buffer,p,a.length).set(a)},find=id=>{words(id);return x.find()};
const L=new Float32Array(1024),R=new Float32Array(1024),run=(v,s)=>{let top=0;for(let i=0;i<Math.max(1,Math.round(s*48000/480));i++){v.run(480,L,R);for(let k=0;k<480;k++){assert(Number.isFinite(L[k])&&Number.isFinite(R[k]));top=Math.max(top,Math.abs(L[k]),Math.abs(R[k]))}}return top};
const test=(name,f)=>{f();console.log('合格',name)};

test('100 種類とも音が出て、割れない',()=>{assert.equal(list.length,100);for(const o of list){const v=new Voice(bytes,48000,()=>{});words(o.id);const n=find(o.id);v.told(['pick',n]);v.told(['note',x.keys(n)&255,.8]);const top=run(v,.8);assert(top>.01&&top<1,`${o.id} ${top}`)}});
test('いま鳴る音の説明は、替えた 14 種類だけ新しいモデルを指す',()=>{assert.equal(list.filter(o=>o.live).length,14);assert(list.find(o=>o.id=='taiko').live&&!list.find(o=>o.id=='flute').live)});
test('続けて押した鍵は、押している間は切れない',()=>{const v=new Voice(bytes,48000,()=>{});v.told(['pick',find('violin')]);v.told(['note',69,.8]);run(v,.02);v.told(['note',69,0]);run(v,.04);v.told(['note',69,.8]);run(v,1);assert(v.live.has(69));assert(run(v,.1)>.05)});
const violin=list.find(o=>o.id=='violin'),n=find('violin'),open=zoom=>{words(violin.svg);x.w_open(1,n,1,zoom)},value=i=>x.w_value(1,n,i),press=(a,b)=>{x.w_touch(1,1,a,b,a,b,1);x.w_touch(1,3,a,b,a,b,1)};
const room=violin.svg.match(/data-k="room[^"]*"/)[0].match(/@[\d.]+,[\d.]+/g).map(p=>p.slice(1).split(',').map(Number));
const drag=()=>{const[[a,b],[c,d]]=room,m=[(a+c)/2,(b+d)/2];x.w_touch(1,1,...m,...m,1);x.w_touch(1,2,c,d,...m,1);x.w_touch(1,3,c,d,...m,1)};
test('窓の大きさを変えても、つまみの値が残る',()=>{open(1);const was=value(2);drag();const now=value(2);assert(now>was+.2,`${was} ${now}`);open(1.5);assert.equal(value(2),now)});
test('別の楽器を選ぶと、つまみは初めの値に戻る',()=>{open(1);drag();const now=value(2);const other=find(list[1].id);words(list[1].svg);x.w_open(1,other,1,1);open(1);assert(value(2)<now)});
test('音色名を押しても、つまみが動く',()=>{open(1);press(360,16);for(let i=0;i<30;i++)x.w_step(1,.05);const was=value(2);drag();assert(value(2)>was+.2)});
test('つまみの数字を打ち込める',()=>{open(1);for(let i=0;i<8&&!x.w_writes(1);i++){x.w_key(1,7);x.w_key(1,8);if(!x.w_writes(1))x.w_key(1,8)}assert(x.w_writes(1),'打ち込みが始まらない');const all=()=>[0,1,2,3].map(value).join();const was=all();for(let i=0;i<8;i++)x.w_key(1,10);for(const c of'20')x.w_key(1,c.codePointAt(0));x.w_key(1,8);assert(!x.w_writes(1));assert.notEqual(all(),was)});
test('Bypass と Output が音に効く',()=>{const v=new Voice(bytes,48000,()=>{}),level=(...set)=>{v.told(['set',0,100,60,...set]);run(v,.3);return run(v,.3)};v.told(['pick',n]);v.told(['note',69,.8]);run(v,.5);const full=level(0,0),low=level(-24,0),off=level(0,1);assert(low<full*.09&&low>full*.04,`${full} ${low}`);assert(off<1e-4,`${off}`);assert(level(0,0)>full*.7)});
