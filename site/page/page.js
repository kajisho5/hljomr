// 音を出す、弾く、図とつまみを動かす、砂へ音を渡す
{
const $=i=>document.getElementById(i),every=(q,f)=>document.querySelectorAll(q).forEach(f),calm=matchMedia('(prefers-reduced-motion:reduce)'),white=k=>[0,2,4,5,7,9,11].includes(k%12);
const ja=document.documentElement.lang=='ja';
const HOW=ja?{piano:'フェルトのハンマーが、弦を打ちます。',pluck:'はじかれた弦と胴が、いっしょに響きます。',strike:'形と材料で決まるいくつもの響きが、同時に鳴り始めます。',BOW:'弓が弦をこすり続けます。',JET:'息が縁に当たって、管の中の空気を揺らします。',CONE:'リードが開いたり閉じたりして、管の中の空気を揺らします。',TUBE:'リードが開いたり閉じたりして、管の中の空気を揺らします。',LIP:'くちびるが震えて、管の中の空気を揺らします。',tangent:'押した鍵の部品が、弦に当たります。',wind:'送られた風が、管の中の空気を揺らします。',TONGUE:'薄い舌が、空気の流れで震えます。'}:{piano:'A felt hammer strikes the strings.',pluck:'The plucked string and the body ring together.',strike:'Shape and material set many tones ringing at once.',BOW:'The bow keeps rubbing the string.',JET:'Breath hits an edge and sets the air in the tube moving.',CONE:'A reed opens and closes, and sets the air in the tube moving.',TUBE:'A reed opens and closes, and sets the air in the tube moving.',LIP:'Lips buzz and set the air in the tube moving.',tangent:'A part of the key itself touches the string.',wind:'Blown air sets the air in the pipe moving.',TONGUE:'A thin tongue flutters in the stream of air.'};
const PLACES=ja?{'Bowed strings':'弓で弾く弦楽器','Plucked strings and guitars':'はじく弦楽器とギター','Woodwinds':'木管楽器','Brass':'金管楽器','Keyboards and free reeds':'鍵盤とリード','Tuned percussion':'音程のある打楽器','Drums and membranes':'太鼓','Cymbals and auxiliary percussion':'シンバルと小物の打楽器','Japanese instruments':'日本の楽器'}:{};
const SAY=ja?{auto:'自動で弾く',stop:'止める',none:'このブラウザは音の計算に対応していません。',stuck:'このブラウザでは音の計算を動かせませんでした。',halt:'音の計算が止まりました。ページを開き直してください。',fail:'音を出せませんでした。',again:'音が始まりません。もう一度、押してください。',load:'読み込めませんでした。ページを開き直してください。'}
 :{auto:'Play for me',stop:'Stop',none:'This browser cannot run the sound calculation.',stuck:'The sound calculation did not start in this browser. ',halt:'The sound calculation stopped. Please reload the page.',fail:'The sound could not start. ',again:'The sound has not started. Please press again.',load:'The page could not load everything. Please reload it.'};
const FEW=['piano','violin','flute','alto-saxophone','trumpet','koto','marimba','taiko'];
let bytes=null,all=[],at=0,x=null,rate=48000,silent=null,playing=false,loud=false,peak=0;
const trouble=t=>{$('trouble').textContent=t;$('trouble').hidden=!t};
const name=o=>o.id=='piano'?(ja?'グランドピアノ':'Grand piano'):ja?o.ja:o.en,held_=o=>['BOW','wind','JET','CONE','TUBE','LIP','TONGUE'].includes(o.how);

// ---- 図。プラグインと同じコードが描く。figure は図だけ、window はつまみも含む画面全体
const words=text=>{const a=new TextEncoder().encode(text),p=x.words(a.length);new Uint8Array(x.memory.buffer,p,a.length).set(a)};
const bare=svg=>svg.replace(/data-k="([^"]*)"/g,(_,s)=>`data-k="${s.replace(/@([\d.]+),([\d.]+)/g,(_,a,b)=>`@${a},${+b+3000}`)}"`);
function edges(svg){const s=new DOMParser().parseFromString(svg.replace(/<g data-k="[^"]*">\s*<\/g>/g,''),'image/svg+xml').documentElement;s.style.cssText='position:absolute;left:-9999px;top:0;width:720px;height:400px';document.body.append(s);
 for(const e of s.querySelectorAll('[data-m^=string]')){const n=e.dataset.m.match(/-?[\d.]+/g).map(Number),l=document.createElementNS('http://www.w3.org/2000/svg','path');l.setAttribute('d',`M${n[0]} ${n[1]-12}L${n[2]} ${n[3]+12}`);e.append(l)}
 const b=s.getBBox();s.remove();return[Math.max(0,b.x-14),Math.max(0,b.y-22),Math.min(720,b.x+b.width+14),Math.min(400,b.y+b.height+16)]}
const faces=[{w:0,cv:$('figure'),box:$('stage'),dark:0},{w:1,cv:$('window'),box:$('window').parentElement,dark:1}];
for(const f of faces){f.cx=f.cv.getContext('2d');f.stale=true;f.sharp=1;f.spent=f.count=0;new IntersectionObserver(e=>{f.seen=e.at(-1).isIntersecting;if(!loud)demo()},{rootMargin:'60px'}).observe(f.box);new ResizeObserver(()=>f.stale=true).observe(f.box)}
function lay(f){const o=all[at],W=f.box.clientWidth,H=f.box.clientHeight;f.stale=false;let a=0,b=0,c=720,d=400;
 if(!f.w){o.cut??=edges(o.svg);[a,b,c,d]=o.cut;c=innerWidth>700?700:Math.min(c,596)}
 const s=Math.min(W/(c-a),H/(d-b)),zoom=Math.min(4,s*Math.min(2.5,devicePixelRatio||1)*f.sharp,3.3);words(f.w?o.svg:bare(o.svg));x.w_open(f.w,o.n,f.dark,zoom);f.wide=x.w_wide(f.w);f.tall=x.w_tall(f.w);f.scale=s;f.cv.width=f.wide;f.cv.height=f.tall;if(f.w&&loud)knobs();
 if(!f.w)Object.assign(f.cv.style,{width:720*s+'px',height:400*s+'px',left:(W-(c-a)*s)/2-a*s+'px',top:(H-(d-b)*s)/2-b*s+'px',clipPath:`inset(${b*s}px ${(720-c)*s}px ${(400-d)*s}px ${a*s}px)`})}
function draw(f,dt){if(!f.seen)return;if(f.stale)lay(f);const t=performance.now();x.w_step(f.w,calm.matches?0:dt);const p=x.w_paint(f.w);if(!p)return;
 f.cx.putImageData(new ImageData(new Uint8ClampedArray(x.memory.buffer,p,f.wide*f.tall*4),f.wide,f.tall),0,0);f.spent+=performance.now()-t;if(++f.count==40){if(f.spent/40>11&&f.sharp>.5&&!f.busy){f.sharp*=.8;f.stale=true}f.spent=f.count=0}}
function hear(n,l,r,s,from){let e=0;for(let i=0;i<n;i+=2)e+=l[i]*l[i];Sand?.hear(Math.pow(Math.sqrt(e/(n/2))*3.2,.75));if(!x||document.hidden)return;
 for(const f of faces)if(f.seen&&!f.stale){const p=new Float32Array(x.memory.buffer,x.sound(),8192);p.set(l.subarray(0,n));p.set(r.subarray(0,n),4096);new Float32Array(x.memory.buffer,x.shown(),n/32).set(s.subarray(0,n/32));x.w_hear(f.w,n,from)}}
// 窓が返す値は 0 から 1 の割合。つまみの幅に直して、音へ渡す
function knobs(){const o=all[at],least=o.id=='piano'||held_(o)?0:10,wide=[[-100,100],[least,200],[0,200],[-24,24],[0,1]];send(['set',...wide.map(([a,b],n)=>a+(b-a)*x.w_value(1,o.n,n))])}
let before=performance.now();
function loop(now){const dt=Math.min(.05,(now-before)/1e3);before=now;for(const f of faces)draw(f,dt);Sand?.frame(dt,calm.matches);requestAnimationFrame(loop)}

// つまみを動かす
{const f=faces[1],c=f.cv;let from=null,taps=0,last=0;const spot=e=>{const r=c.getBoundingClientRect();return[(e.clientX-r.left)/r.width*720,(e.clientY-r.top)/r.height*400]};
 const touch=(phase,e)=>{if(!x||f.stale)return;const p=spot(e);if(phase==1){taps=performance.now()-last<350?taps+1:1;last=performance.now();from=p;f.busy=true}if(phase>2)f.busy=false;x.w_touch(1,phase,p[0],p[1],...(from||p),taps||1);if(phase&&loud)knobs()};
 // 指では、つまみをつかんだときだけ横の動きを受け取り、縦の動きはページを送る
 c.addEventListener('pointerdown',e=>{if(e.button)return;try{c.setPointerCapture(e.pointerId)}catch{}wake();touch(1,e)});c.addEventListener('pointermove',e=>touch(from?2:0,e));
 c.addEventListener('pointerup',e=>{touch(3,e);from=null;wake();if(e.pointerType=='touch'&&x?.w_writes(1))x.w_key(1,9)});c.addEventListener('pointercancel',e=>{touch(4,e);from=null});c.addEventListener('pointerleave',e=>{if(!from)touch(4,e)});
 // キーボードでは、Tab でつまみを移り、矢印で動かし、数字を打ち込む。最後まで移ったら、次の Tab でページへ戻る。指で数字に触れたときは、打ち込む手段がないので取り消す（上）
 const CODES=['ArrowLeft','ArrowRight','ArrowUp','ArrowDown','Home','End','Tab','Enter','Escape','Backspace','Delete'];let steps=0;
 c.addEventListener('focus',()=>steps=0);c.addEventListener('blur',()=>{x?.w_key(1,9);x?.w_key(1,9)});
 c.addEventListener('keydown',e=>{if(!x||f.stale||e.metaKey||e.ctrlKey||e.altKey)return;if(e.key=='Tab'&&(e.shiftKey||++steps>5))return;const n=CODES.indexOf(e.key)+1,code=n||([...e.key].length==1?e.key.codePointAt(0):0);if(!code||!n&&!x.w_writes(1))return;if(x.w_key(1,code)||n==7){e.preventDefault();e.stopPropagation();if(loud)knobs()}})}

// ---- 音。音声スレッドで計算する。使えなければ、裏のスレッドで計算して少し先まで並べる
const Ctx=window.AudioContext||window.webkitAudioContext;let box=null,node=null,tell=()=>{},making=null,ahead=0;
function got(m,from){const[k,a,b,c,d]=m;
 if(k=='heard'){for(const v of b)if(Math.abs(v)>peak)peak=Math.abs(v);hear(a,b,c,d,from)}
 else if(k=='lit')light(a,b);
 else if(k=='done'){for(const key of[...lit])if(!mine.has(key))light(key,0);playing=false;auto();if(!loud)setTimeout(demo,900)}}
function thread(from,hearing){
 const here=()=>{const v=new Voice(bytes,from,hearing),L=new Float32Array(1024),R=new Float32Array(1024);let on=false,start=0,done=0;
  setInterval(()=>{if(!on)return;const want=(performance.now()-start)/1e3*from;if(want-done>from*.3){start=performance.now();done=0;return}while(done<want){v.run(1024,L,R);done+=1024}},8);
  return m=>{if(m[0]=='rest')on=false;else{v.told(m);if(!on){on=true;start=performance.now();done=0}}}};
 let to=null,wait=[];const use=f=>{to=f;for(const m of wait)f(m);wait=[]},tries=['/worker.js'];
 const next=()=>{const u=tries.shift();if(!u){try{use(here())}catch(e){console.error(e);trouble(SAY.stuck+e.message)}return}
  let w,ok=false;const bad=()=>{if(ok)return;ok=true;try{w?.terminate()}catch{}next()};try{w=new Worker(u)}catch{return next()}
  w.onerror=()=>bad();setTimeout(bad,4000);w.onmessage=e=>{if(e.data[0]=='begun'){if(!ok){ok=true;use(m=>w.postMessage(m))}}else hearing(e.data)};w.postMessage(['begin',bytes,from])};
 next();return m=>to?to(m):wait.push(m)}
function make(){
 try{if(navigator.audioSession)navigator.audioSession.type='playback'}catch{}
 return making||(making=(async()=>{
  if(!Ctx)throw Error(SAY.none);box=new Ctx({latencyHint:'interactive'});rate=box.sampleRate;
  try{if(!box.audioWorklet)throw Error('no worklet');await box.audioWorklet.addModule('/worklet.js');node=new AudioWorkletNode(box,'voice',{numberOfInputs:0,outputChannelCount:[2],processorOptions:{bytes}});node.onprocessorerror=()=>trouble(SAY.halt);node.port.onmessage=e=>got(e.data,rate);node.connect(box.destination);tell=m=>node.port.postMessage(m);document.body.dataset.sound='worklet'}
  catch(e){console.warn('音声スレッドが使えないため、裏のスレッドで計算します',e);document.body.dataset.sound='worker';
   tell=thread(rate,m=>{if(m[0]=='heard'&&box.state=='running'){const b=box.createBuffer(2,m[1],rate),s=box.createBufferSource();b.copyToChannel(m[2].subarray(0,m[1]),0);b.copyToChannel(m[3].subarray(0,m[1]),1);s.buffer=b;s.connect(box.destination);if(ahead<box.currentTime+.01)ahead=box.currentTime+.06;s.start(ahead);ahead+=b.duration}got(m,rate)})}
  tell(['pick',all[at].n])})().catch(e=>{making=null;trouble(SAY.fail+e.message);throw e}))}
// ブラウザは、触れたときにしか音を始めさせない
const start=()=>{if(box&&box.state!='running')box.resume().then(()=>trouble(''),()=>{})};
function wake(){if(!all.length)return;if(!loud){loud=true;silent?.(['rest']);for(const k of[...lit])light(k,0);setTimeout(()=>{if(box?.state!='running')trouble(SAY.again)},4000)}make().catch(()=>{});start();making?.then(start,()=>{})}
const send=m=>{wake();making?.then(()=>tell(m),()=>{})};
document.addEventListener('visibilitychange',()=>{if(!document.hidden&&loud)start()});

// ---- 自動で弾く。その楽器の音域に収まる、短い音の並び
function line(o){const fit=k=>{while(k>o.hi)k-=12;while(k<o.lo)k+=12;return Math.min(o.hi,Math.max(o.lo,k))},g=o.group,b=o.base,out=[],put=(t,k,l,f)=>out.push([t,fit(k),f],[t+l,fit(k),0]);
 if(g.startsWith('Drums')||g.startsWith('Cymbals')||o.id=='taiko'||o.id=='kotsuzumi'){[[0,0,.95],[.5,0,.45],[.75,3,.6],[1,7,.8],[1.5,0,.5],[1.75,5,.65],[2,0,1],[2.5,3,.55],[2.75,3,.4],[3,7,.8],[3.25,5,.6],[3.5,3,.7],[4,0,1]].forEach(([t,k,f])=>put(t*.62,b+k,.2,f));return[out,4.6]}
 if(held_(o)){let t=0;for(const[k,l,f]of[[0,1,.6],[2,.5,.55],[4,.5,.65],[7,1.5,.8],[5,.5,.6],[4,1,.6],[2,1,.55],[0,2,.7]]){put(t*.5,b+k,l*.5-.03,f);t+=l}return[out,4.8]}
 [[0,-12,.7],[0,0,.6],[.5,7,.5],[1,12,.6],[1.5,16,.65],[2,-15,.7],[2,4,.55],[2.5,9,.5],[3,12,.6],[3.5,16,.6],[4,-7,.7],[4,5,.55],[4.5,9,.5],[5,12,.6],[5.5,17,.7],[6,-5,.75],[6,7,.55],[6.5,11,.5],[7,14,.6],[7.5,19,.75],[8,-12,.8],[8.04,0,.6],[8.08,7,.6],[8.12,16,.7],[8.16,24,.7]].forEach(([t,k,f])=>put(t*.44,b+k,t>=8?2.2:.7,f));return[out,6.4]}
const auto=()=>{every('.auto',b=>b.textContent=playing?SAY.stop:SAY.auto);every('[data-play]',b=>{b.textContent=playing&&b.dataset.play==all[at]?.id?SAY.stop:b.dataset.said??=b.textContent})};
function play(){if(!all.length)return;if(playing){playing=false;send(['hush'])}else{const[a,b]=line(all[at]);playing=true;send(['phrase',a,b])}auto()}
// まだ音を出していない間は、同じ計算を無音で動かして、図だけを見せる
let shown=-1,showing=0;function demo(){if(loud||calm.matches||!all.length||!faces.some(f=>f.seen)&&!['name','string','air','skin','plate'].includes(Sand?.now)){silent?.(['rest']);showing=0;return}
 const o=all[at];if(showing>performance.now()&&shown==at)return;silent??=thread(48000,m=>{if(!loud)got(m,48000)});if(shown!=at){silent(['pick',o.n]);shown=at}const[a,b]=line(o);showing=performance.now()+(b+.4)*1e3;silent(['phrase',a.map(([t,k,f])=>[t+.4,k,f]),b+.4])}

// ---- 鍵盤
let low=48,many=10,shift=0;const lit=new Set(),mine=new Set(),held=new Map(),keys=new Map();
function light(k,f){f>0?lit.add(k):lit.delete(k);keys.get(k)?.classList.toggle('on',f>0)}
function board(){many=innerWidth<520?10:innerWidth<900?15:innerWidth<1300?22:29;const o=all[at],span={10:17,15:25,22:37,29:49}[many];
 low=Math.floor(o.base/12)*12;if(many>15)low-=12;while(low+span>o.hi+12&&low-12>=0)low-=12;if(o.base<low)low=Math.floor(o.base/12)*12;low+=shift*12;$('lower').disabled=low<=o.lo;$('higher').disabled=low+span>o.hi;
 keys.clear();const b=$('board');b.replaceChildren();let n=0;for(let k=low;n<many;k++){if(!white(k))continue;const i=document.createElement('i');i.dataset.k=k;keys.set(k,i);b.append(i);n++;
  if(n<many&&!white(k+1)){const u=document.createElement('u');u.dataset.k=k+1;u.style.left=(n-.31)/many*100+'%';u.style.width=.62/many*100+'%';keys.set(k+1,u)}}
 for(const[k,e]of keys){if(e.tagName=='U')b.append(e);if(k<o.lo||k>o.hi)e.classList.add('out');if(lit.has(k))e.classList.add('on')}}
$('lower').onclick=()=>{shift--;board()};$('higher').onclick=()=>{shift++;board()};
const press=(k,f)=>{const o=all[at];if(k<o.lo||k>o.hi)return;if(playing){playing=false;auto();send(['hush'])}mine.add(k);send(['note',k,f]);light(k,f)},lift=k=>{if([...held.values()].includes(k))return;mine.delete(k);send(['note',k,0]);light(k,0)};
{const b=$('board'),find=e=>{const t=document.elementFromPoint(e.clientX,e.clientY);if(!t?.dataset.k||t.parentElement!=b)return null;const r=t.getBoundingClientRect();return[+t.dataset.k,.35+.6*Math.min(1,Math.max(0,(e.clientY-r.top)/r.height))]};
 b.addEventListener('pointerdown',e=>{if(e.button)return;try{b.setPointerCapture(e.pointerId)}catch{}const k=find(e);held.set(e.pointerId,k?k[0]:null);if(k)press(...k)});
 b.addEventListener('pointermove',e=>{if(!held.has(e.pointerId))return;const k=find(e),was=held.get(e.pointerId);if(!k||k[0]===was)return;held.set(e.pointerId,k[0]);if(was!=null)lift(was);press(...k)});
 for(const n of['pointerup','pointercancel','lostpointercapture'])b.addEventListener(n,e=>{if(!held.has(e.pointerId))return;const k=held.get(e.pointerId);held.delete(e.pointerId);if(k!=null)lift(k);if(n=='pointerup')wake()});
 b.addEventListener('contextmenu',e=>e.preventDefault());
 const LETTERS='awsedftgyhujkolp;';
 addEventListener('keydown',e=>{if(!all.length||e.repeat||e.metaKey||e.ctrlKey||e.altKey)return;const i=e.key.length==1?LETTERS.indexOf(e.key.toLowerCase()):-1;if(i<0)return;const k=low+(many>15?12:0)+i,id='k'+e.code;held.set(id,k);press(k,.75)});
 addEventListener('keyup',e=>{const id='k'+e.code,k=held.get(id);if(k===undefined)return;held.delete(id);lift(k)});
 addEventListener('blur',()=>{const a=[...held.values()];held.clear();for(const k of a)if(k!=null)lift(k)})}
// 図や砂に触れると、いま選んでいる楽器が鳴る
const until=new Map();function hit(k=all[at].base){clearTimeout(until.get(k));press(k,.8);until.set(k,setTimeout(()=>{until.delete(k);lift(k)},held_(all[at])?700:350))}
$('stage').onclick=()=>hit();
every('.hero,.step,.end,.size',s=>s.addEventListener('click',e=>{if(e.target.closest('a,button')||!all.length)return;Sand?.tap(e.clientX,e.clientY);const o=all[at],t=[0,2,4,7,9,12,14,16][Math.min(7,e.clientX/innerWidth*8|0)];hit(Math.min(o.hi,Math.max(o.lo,o.base+t)))}));

// ---- 楽器を選ぶ
function pick(n,quiet){for(const k of[...lit])light(k,0);for(const t of until.values())clearTimeout(t);until.clear();mine.clear();held.clear();playing=false;at=n;shift=0;const o=all[at];$('who').textContent=$('who2').textContent=name(o);$('how1').textContent=HOW[o.how];$('cited').textContent=ja?`${name(o)}の研究記録`:`${name(o)} research record:`;$('doi').textContent='DOI '+o.doi;$('doi').href='https://doi.org/'+o.doi;$('cite').hidden=false;$('z1').hidden=o.live;$('z2').hidden=!o.live;board();for(const f of faces)f.stale=true;
 every('[data-n]',b=>b.setAttribute('aria-pressed',b.dataset.n==at));if(quiet){if(loud)send(['pick',o.n])}else{send(['pick',o.n]);play()}auto()}
const button=(o,n)=>{const b=document.createElement('button');b.type='button';b.dataset.n=n;b.textContent=name(o);b.onclick=()=>at==n&&loud?play():pick(n);return b};
every('.auto',b=>b.onclick=play);every('[data-play]',b=>b.onclick=()=>{if(!all.length)return;const n=all.findIndex(o=>o.id==b.dataset.play);n==at&&loud?play():pick(n);const r=b.getBoundingClientRect();Sand?.tap(r.left+r.width/2,r.top)});
let wide=innerWidth;addEventListener('resize',()=>{if(innerWidth!=wide&&all.length){wide=innerWidth;board()}});
if(!Sand)$('sand').remove();
{const now=new Map(),io=new IntersectionObserver(es=>{for(const e of es)now.set(e.target,e.isIntersecting);for(const[s,on]of now)if(on){Sand?.go(s.dataset.sand);
  // 音を出す前は、その場面の楽器を無音で動かす
  const id=s.querySelector('[data-play]')?.dataset.play;if(!loud&&id&&all.length&&all[at].id!=id)pick(all.findIndex(o=>o.id==id),true);if(!loud)demo()}},{rootMargin:'-52% 0px -47% 0px'});every('[data-sand]',s=>io.observe(s))}
requestAnimationFrame(loop0);function loop0(t){if(x)return loop(t);Sand?.frame(.016,calm.matches);requestAnimationFrame(loop0)}

(async()=>{
 const get=async(u,how)=>{const r=await fetch(u);if(!r.ok)throw Error(u+' '+r.status);return r[how]()};
 const[list,code]=await Promise.all([get('/instruments.json','json'),get('/engine.wasm','arrayBuffer')]);bytes=code;x=(await WebAssembly.instantiate(bytes,{})).instance.exports;
 for(const o of list){words(o.id);o.n=x.find();const k=x.keys(o.n);[o.base,o.lo,o.hi]=[k&255,k>>8&255,k>>16&255]}all=list;
 for(const id of FEW){const n=all.findIndex(o=>o.id==id);$('few').append(button(all[n],n))}
 for(const g of new Set(all.map(o=>o.group))){const s=document.createElement('section'),h=document.createElement('h3'),d=document.createElement('div');h.textContent=PLACES[g]||g;all.forEach((o,n)=>{if(o.group==g)d.append(button(o,n))});s.append(h,d);$('list').append(s)}
 pick(all.findIndex(o=>o.id=='piano'),true);demo();
})().catch(e=>{console.error(e);trouble(SAY.load)});
}
