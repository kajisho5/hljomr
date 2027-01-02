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
const tunes=vm.runInNewContext(fs.readFileSync(path.join(D,'tunes.js'),'utf8')+';tunes',{Math,Map,Error,Array});
test('自動で弾く曲は 100 種類とも別々で、音域の中にあり、鳴りっぱなしにならない',()=>{const seen=new Set();for(const o of list){const[a,end]=tunes(o.id),r=x.keys((words(o.id),x.find())),low=r>>8&255,high=r>>16&255,on=new Set();assert(end>5&&end<=15.5,`${o.id} ${end}`);
 for(const[t,k,f]of a){assert([t,k,f].every(Number.isFinite)&&t>=0&&t<=end,o.id);if(k<0)continue;assert(k>=low&&k<=high,`${o.id} 音域外 ${k}`);if(f>0){assert(!on.has(k),`${o.id} 離す前に押した ${k}`);on.add(k)}else on.delete(k)}
 assert.equal(on.size,0,o.id);assert(end-Math.max(...a.map(e=>e[0]))<1.01,`${o.id} 最後の音のあとが長い`);
  // 音程が急に跳ぶのは、音の始まりか、何も押していないときだけ
  let was=0;const down=new Set(),starts=a.filter(e=>e[1]>=0&&e[2]>0).map(e=>e[0]);for(const[t,k,f]of a){if(k>=0){f>0?down.add(k):down.delete(k)}else if(k==-2){if(Math.abs(f-was)>.3)assert(!down.size||starts.some(s=>Math.abs(s-t)<.03),`${o.id} ${t.toFixed(2)} 秒で、鳴っている音の高さが跳ぶ`);was=f}}
  seen.add(JSON.stringify(a.filter(e=>e[1]>=0).map(e=>[e[0].toFixed(2),e[1]])))}assert.equal(seen.size,100)});
// 440 Hz と 466 Hz のどちらが強いか
const which=(bend)=>{const v=new Voice(bytes,48000,()=>{});v.told(['pick',find('violin')]);v.told(['phrase',[[0,69,.7],[0,-2,bend],[2,69,0]],3]);const all=[];for(let i=0;i<150;i++){v.run(480,L,R);if(i>60)all.push(...L.slice(0,480))}const at=F=>{let a=0,b=0;all.forEach((y,i)=>{const w=.5-.5*Math.cos(2*Math.PI*i/all.length);a+=y*w*Math.cos(2*Math.PI*F*i/48000);b+=y*w*Math.sin(2*Math.PI*F*i/48000)});return Math.hypot(a,b)};return at(466.16)/at(440)};
test('曲の中の、音程を曲げる指示が効く',()=>{const flat=which(0),up=which(1);assert(flat<.5&&up>2,`${flat} ${up}`)});
test('曲の中の、ピアノのペダルの指示が効く',()=>{const left=p=>{const v=new Voice(bytes,48000,()=>{});v.told(['pick',find('piano')]);v.told(['phrase',[[0,-3,p],[0,60,.6],[.3,60,0]],4]);run(v,1.2);return run(v,.3)};const up=left(0),down=left(1);assert(down>4*up,`${down} ${up}`)});
test('途中で止めても余韻の高さは跳ばず、次に弾くと元の高さに戻る',()=>{const v=new Voice(bytes,48000,()=>{}),sent=[];v.told(['pick',find('violin')]);const x=v.x;v.x={...x,a_bend:b=>(sent.push(b),x.a_bend(b))};v.told(['phrase',[[0,69,.7],[.1,-2,1],[2,69,0]],3]);run(v,.5);v.told(['hush']);assert.equal(sent.at(-1),1);v.told(['note',69,.7]);assert.equal(sent.at(-1),0)});
test('手で止めると、シンバルの音が消え、次の音は鳴る',()=>{const level=grab=>{const v=new Voice(bytes,48000,()=>{});v.told(['pick',find('crash-cymbal')]);v.told(['phrase',[[0,60,.9],[.1,60,0],...(grab?[[.3,-4,0]]:[]),[1,60,.9],[1.1,60,0]],3]);run(v,.5);const mid=run(v,.3);run(v,.15);return[mid,run(v,.3)]};const[free]=level(false),[held,again]=level(true);assert(held<free*.01&&again>free,`${held} ${free} ${again}`)});
test('手で止める速さは、出力のサンプルレートで変わらない',()=>{const gone=rate=>{const v=new Voice(bytes,rate,()=>{});v.told(['pick',find('crash-cymbal')]);v.told(['note',60,.9]);const go=s=>{let top=0;for(let i=0;i<s*rate/32;i++){v.run(32,L,R);top=0;for(let k=0;k<32;k++)top=Math.max(top,Math.abs(L[k]))}return top};go(.2);v.x.a_grab();let i=0;while(i<300&&go(32/rate)>0)i++;return i*32/rate};for(const rate of[48000,96000])assert(Math.abs(gone(rate)-.08)<.003,`${rate} ${gone(rate)}`)});
test('続けて押した鍵は、押している間は切れない',()=>{const v=new Voice(bytes,48000,()=>{});v.told(['pick',find('violin')]);v.told(['note',69,.8]);run(v,.02);v.told(['note',69,0]);run(v,.04);v.told(['note',69,.8]);run(v,1);assert(v.live.has(69));assert(run(v,.1)>.05)});
const violin=list.find(o=>o.id=='violin'),n=find('violin'),open=zoom=>{words(violin.svg);x.w_open(1,n,1,zoom)},value=i=>x.w_value(1,n,i),press=(a,b)=>{x.w_touch(1,1,a,b,a,b,1);x.w_touch(1,3,a,b,a,b,1)};
const room=violin.svg.match(/data-k="room[^"]*"/)[0].match(/@[\d.]+,[\d.]+/g).map(p=>p.slice(1).split(',').map(Number));
const drag=()=>{const[[a,b],[c,d]]=room,m=[(a+c)/2,(b+d)/2];x.w_touch(1,1,...m,...m,1);x.w_touch(1,2,c,d,...m,1);x.w_touch(1,3,c,d,...m,1)};
test('窓の大きさを変えても、つまみの値が残る',()=>{open(1);const was=value(2);drag();const now=value(2);assert(now>was+.2,`${was} ${now}`);open(1.5);assert.equal(value(2),now)});
test('別の楽器を選ぶと、つまみは初めの値に戻る',()=>{open(1);drag();const now=value(2);const other=find(list[1].id);words(list[1].svg);x.w_open(1,other,1,1);open(1);assert(value(2)<now)});
test('音色名を押しても、つまみが動く',()=>{open(1);press(360,16);for(let i=0;i<30;i++)x.w_step(1,.05);const was=value(2);drag();assert(value(2)>was+.2)});
test('つまみの数字を打ち込める',()=>{open(1);for(let i=0;i<8&&!x.w_writes(1);i++){x.w_key(1,7);x.w_key(1,8);if(!x.w_writes(1))x.w_key(1,8)}assert(x.w_writes(1),'打ち込みが始まらない');const all=()=>[0,1,2,3].map(value).join();const was=all();for(let i=0;i<8;i++)x.w_key(1,10);for(const c of'20')x.w_key(1,c.codePointAt(0));x.w_key(1,8);assert(!x.w_writes(1));assert.notEqual(all(),was)});
test('Bypass と Output が音に効く',()=>{const v=new Voice(bytes,48000,()=>{}),level=(...set)=>{v.told(['set',0,100,60,...set]);run(v,.3);return run(v,.3)};v.told(['pick',n]);v.told(['note',69,.8]);run(v,.5);const full=level(0,0),low=level(-24,0),off=level(0,1);assert(low<full*.09&&low>full*.04,`${full} ${low}`);assert(off<1e-4,`${off}`);assert(level(0,0)>full*.7)});
