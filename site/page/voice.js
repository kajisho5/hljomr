// 音の計算を動かす部分。音声スレッド（worklet.js）、裏のスレッド（worker.js）、画面のスレッドのどれでも使う
class Voice{
 constructor(bytes,rate,tell){this.x=new WebAssembly.Instance(new WebAssembly.Module(bytes),{}).exports;this.rate=rate;this.tell=tell;this.now=0;this.todo=[];this.live=new Set();this.next=null;this.fade=1;this.n=0;this.born={};this.idle=0;
  this.heard=[new Float32Array(1024),new Float32Array(1024),new Float32Array(32)]}
 make(i){this.x.a_make(i,this.rate);this.at=this.x.sound();this.on=true;this.idle=0;this.tell(['ready',i])}
 // 曲が終わっても、余韻が跳ばないように音程はそのままにし、次に弾くときに戻す
 press(k,f){if(!this.on)return;if(f>0&&this.bent){this.bent=false;this.x.a_bend(0)}f>0?this.live.add(k):this.live.delete(k);if(f>0){this.born[k]=this.now;this.idle=0}this.x.a_note(k,f)}
 hush(){this.todo=[];for(const k of this.live)this.x.a_note(k,0);this.live.clear();this.bent=true;if(this.on)this.x.a_pedal(0)}
 told([what,a,b,c,d,e]){
  if(what=='pick'){if(this.on){this.hush();this.next=a}else this.make(a)}
  // すぐ離しても鳴るように、鍵は 0.09 秒は押したままにする
  else if(what=='note'){if(b>0){if(this.todo.some(e=>e[3]&&e[1]==a)){this.todo=this.todo.filter(e=>!(e[3]&&e[1]==a));this.press(a,0)}this.press(a,b)}else{const wait=(this.born[a]??-1e9)+.09*this.rate-this.now;wait>0?this.add([[this.now+wait,a,0,true]]):this.press(a,0)}}
  else if(what=='phrase'){this.hush();this.idle=0;this.add(a.map(([t,k,f])=>[this.now+t*this.rate,k,f]).concat([[this.now+b*this.rate,-1,0]]))}
  else if(what=='set'){if(this.on&&this.next===null)this.x.a_set(a,b,c,d,e)}
  else if(what=='hush'){this.hush();this.tell(['done'])}}
 add(list){this.todo=this.todo.concat(list).sort((a,b)=>a[0]-b[0])}
 // N は 32 の倍数で、1024 以下。1 秒無音が続いたら、次に弾かれるまで計算を休む
 run(N,left,right){
  if(!this.on)return;
  if(this.next===null)while(this.todo.length&&this.todo[0][0]<this.now+N){const[,k,f]=this.todo.shift();if(k==-1){this.bent=true;this.tell(['done'])}else if(k==-2){this.bent=false;this.x.a_bend(f)}else if(k==-4)this.x.a_grab();else if(k==-3)this.x.a_pedal(f);else{this.press(k,f);this.tell(['lit',k,f])}}
  if(this.next===null)this.now+=N;
  if(this.idle>this.rate&&!this.live.size&&this.next===null){left.fill(0);right.fill(0);return}
  this.x.a_run(N);const m=new Float32Array(this.x.memory.buffer,this.at,8192),s=new Float32Array(this.x.memory.buffer,this.x.shown(),N/32);let top=0;
  for(let i=0;i<N;i++){this.fade+=((this.next===null?1:0)-this.fade)*(this.next===null?.02:.004);const l=m[i]*this.fade,r=m[4096+i]*this.fade;left[i]=l;right[i]=r;top=Math.max(top,Math.abs(l),Math.abs(r));this.heard[0][this.n+i]=l;this.heard[1][this.n+i]=r}
  this.idle=top>1e-4?0:this.idle+N;
  this.heard[2].set(s,this.n/32);this.n+=N;
  if(this.n+N>1024){this.tell(['heard',this.n,...this.heard.map(a=>a.slice())]);this.n=0}
  if(this.next!==null&&this.fade<.003){const i=this.next;this.next=null;this.fade=1;this.make(i)}}
}
