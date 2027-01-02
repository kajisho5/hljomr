// 楽器のしくみの図。灰色の所が、鳴っている部分。使い方：node draw.js（pictures/*.svg を書き直す）
// data-m は動き方、data-k はつまみの場所。意味は src/lib.rs にある。@x,y は図の中の場所
const G=(m,s)=>`<g data-m="${m}">${s}</g>`, at=(x,y)=>`@${f(x)},${f(y)}`;
const spot=(id,x0,y0,x1,y1,lx,ly,side,wave)=>`<g data-k="${id} ${at(x0,y0)} ${at(x1,y1)} ${at(lx,ly)} ${side} ${wave?1:0}"></g>`;
// Touch のつまみ。横に動かすものと、縦に動かすもの
const across_=(x0,x1,y,lx,ly,side='left')=>spot('touch',x0,y,x1,y,lx,ly,side), upright=(x,y0,y1,ly=86)=>spot('touch',x,y0,x,y1,x,ly,'middle');
const f=n=>(+n).toFixed(1), P=(a,z)=>'M'+a.map(p=>f(p[0])+' '+f(p[1])).join('L')+(z?'Z':'');
const E=(d,c='b',x='')=>`<path d="${d}" class="${c}" ${x}/>`;
const B=d=>E(d,'b f'), S=d=>G('shade',`<path d="${d}" fill="var(--shade)"/>`), I=d=>`<path d="${d}" fill="var(--ink)"/>`;
const R=(x,y,w,h,c='b f',r=0)=>`<rect x="${f(x)}" y="${f(y)}" width="${f(w)}" height="${f(h)}" rx="${r}" class="${c}"/>`;
const O=(x,y,r,c='b f',ry)=>`<ellipse cx="${f(x)}" cy="${f(y)}" rx="${f(r)}" ry="${f(ry??r)}" class="${c}"/>`;
const N=(n,g)=>Array.from({length:n},(_,i)=>g(i,n>1?i/(n-1):0)).join('');
// なめらかな線の点
function sm(p,k=14,closed){const o=[],n=p.length,at=i=>closed?p[(i+n)%n]:p[Math.max(0,Math.min(n-1,i))];for(let i=0;i<(closed?n:n-1);i++){const[a,b,c,d]=[at(i-1),at(i),at(i+1),at(i+2)];for(let j=0;j<k;j++){const t=j/k;o.push([0,1].map(q=>.5*(2*b[q]+(c[q]-a[q])*t+(2*a[q]-5*b[q]+4*c[q]-d[q])*t*t+(3*b[q]-a[q]-3*c[q]+d[q])*t*t*t)))}}if(!closed)o.push(p[n-1]);return o}
// 中心線の両側に同じ幅を持つ形。横向きと縦向き
const sym=(pr,cy,s=1)=>{const q=s?sm(pr):pr;return P(q.map(([x,h])=>[x,cy-h]).concat(q.map(([x,h])=>[x,cy+h]).reverse()),1)};
const vsym=(pr,cx,s=1)=>{const q=s?sm(pr):pr;return P(q.map(([y,h])=>[cx-h,y]).concat(q.map(([y,h])=>[cx+h,y]).reverse()),1)};
// 揺れる弦。stop は、同じ弦の上で指が動く半音の数。only は、何本目か
const string=(x0,y0,x1,y1,h=11,more='')=>G(`string ${at(x0,y0)} ${at(x1,y1)} ${h} ${more}`,'');
// 曲がった管。半径 r は 0〜1 の道のりで決まる。後から描いた所が手前になる
function tube(pts,rad){const raw=sm(pts,24).filter((p,i,a)=>!i||Math.hypot(p[0]-a[i-1][0],p[1]-a[i-1][1])>1e-6);const c=[raw[0]];let need=1.5,at=raw[0];
  for(let i=1;i<raw.length;i++){let d=Math.hypot(raw[i][0]-at[0],raw[i][1]-at[1]);while(d>=need){const k=need/d;at=[at[0]+(raw[i][0]-at[0])*k,at[1]+(raw[i][1]-at[1])*k];c.push(at);need=1.5;d=Math.hypot(raw[i][0]-at[0],raw[i][1]-at[1])}need-=d;at=raw[i];if(need<=0)need=1.5}
  const n=c.length,R=c.map((_,i)=>rad(i/(n-1))+.9),nor=c.map((_,i)=>{const a=c[Math.max(0,i-2)],b=c[Math.min(n-1,i+2)],d=Math.hypot(b[0]-a[0],b[1]-a[1])||1;return[-(b[1]-a[1])/d,(b[0]-a[0])/d]});
  const side=k=>c.map((p,i)=>[p[0]+k*nor[i][0]*R[i],p[1]+k*nor[i][1]*R[i]]),A=side(-1),Z=side(1);
  const inside=(q,i)=>{const w=Math.ceil(R[i]*2.2/1.5);for(let k=Math.max(0,i-w);k<=Math.min(n-1,i+w);k++){if(Math.abs(k-i)<3)continue;const x=q[0]-c[k][0],y=q[1]-c[k][1],h=x*nor[k][0]+y*nor[k][1],u=x*nor[k][1]-y*nor[k][0];if(Math.abs(u)<1&&Math.abs(h)<R[k]-.7)return 1}return 0};
  let s='';const step=12;for(let i=0;i<n-1;i+=step){const e=Math.min(n-1,i+step),b=Math.max(0,i-1);s+=S(P(A.slice(b,e+1).concat(Z.slice(b,e+1).reverse()),1));for(const L of[A,Z]){let d='',on=0;for(let j=b;j<=e;j++){if(inside(L[j],j)){on=0;continue}d+=(on?'L':'M')+f(L[j][0])+' '+f(L[j][1]);on=1}s+=E(d,'b','stroke-linecap="round"')}}
  const mid=c.map((p,i)=>[p,R[i]]).filter((_,i)=>i%4==0);
  return s+E(P([A[0],Z[0]]),'b')+E(P([A[n-1],Z[n-1]]),'s')+`<path data-m="air ${mid.map(m=>f(m[1])).join(' ')}" d="${P(mid.map(m=>m[0]))}"/>`}
const cone=(a,b)=>t=>a+(b-a)*t, horn=(a,b,p=9,m=a)=>t=>a+(m-a)*t+(b-m)*t**p;
// 操作する所
// 道具の上に置くつまみ。動く幅が短いときは、名前ごと上へずらして長くする
const down=(x,y)=>y>182?upright(x,y-12,124):upright(x,y-12,105,67);
const push=(x,y)=>E(`M${x-7} ${y-5}l6 5l-6 5`,'g')+across_(x-82,x-14,y,x-84,y-46);
const shake=(x,y)=>spot('vibrato',x-82,y+26,x-8,y+26,x-84,y+56,'left',1);
const vibH=(x,y)=>E(`M${x-42} ${y-6}v12M${x+42} ${y-6}v12`,'g')+spot('vibrato',x-42,y,x+42,y,x,y-58,'middle');
const stick=(x,y,o={})=>{const l=o.l||92,a=o.a??-.62,gx=x+l*Math.cos(a),gy=y-(o.r||4)+l*Math.sin(a);return G(`swing ${at(gx,gy)} ${Math.cos(a)>0?1:-1}`,E(`M${x} ${y-(o.r||4)}L${f(x+l*Math.cos(a))} ${f(y-(o.r||4)+l*Math.sin(a))}`,'s')+(o.r?O(x,y-o.r,o.r,o.soft?'b f':'b i'):''))};
const palm=(x,y)=>G('hit 0 -13',B(`M${x-22} ${y-5}C${x-10} ${y-1} ${x+4} ${y-1} ${x+14} ${y-4}C${x+40} ${y-10} ${x+58} ${y-26} ${x+70} ${y-34}L${x+80} ${y-20}C${x+60} ${y-6} ${x+40} ${y+2} ${x+16} ${y+2}C${x} ${y+3} ${x-16} ${y+2} ${x-22} ${y-5}Z`));
const D={};
// ---- 弓
function side({w=232,d=1,neck=220,pin=0,fret=0}){const x=584-w,k=w/232;let s='';if(pin)s+=E(`M584 ${268}H${584+pin}`,'s');
  s+=B(`M${x} 252C${x+48*k} ${244-8*d} ${x+118*k} ${240-8*d} ${x+168*k} ${244-6*d}C${x+200*k} ${245-4*d} ${x+222*k} 248 584 254L584 ${264+16*d}C560 ${270+24*d} 500 ${274+26*d} ${x+98*k} ${274+24*d}C${x+58*k} ${273+24*d} ${x+20*k} ${268+22*d} ${x} ${262+18*d}Z`)+E(`M${x} 257C${x+68*k} 263 ${x+168*k} 263 584 259M${x} ${260+14*d}C${x+68*k} ${256+12*d} ${x+168*k} ${256+12*d} 584 ${260+14*d}`,'h');
  const n=x-neck;s+=B(`M${x} 254L${n} 236C${n-20} 232 ${n-34} 236 ${n-42} 248C${n-50} 262 ${n-32} 272 ${n-22} 262C${n-16} 254 ${n-26} 248 ${n-30} 254M${x} ${262+16*d}C${x-14} 262 ${x-30} 258 ${x-52} 257L${n+8} 246C${n-2} 246 ${n-10} 256 ${n-20} 266`)+I(`M${n+4} 232L${x+76*k} 226L${x+76*k} 234L${n+4} 240Z`)+(fret?N(7,i=>E(`M${f(n+24+i*20)} 227v8`,'l')):'');
  const bx=x+149*k;s+=E(`M${bx-10} 239V${270+24*d}`,'h')+B(`M${bx-7} 240L${bx-3} 206L${bx+3} 206L${bx+9} 240Z`)+E(`M${bx} 206L578 252`,'s');const fx=n+104*(neck/220);s+=string(n+4,231,bx,206,9,'stop 7');
  const wx=bx-36;s+=G('bow 0 -9',I(`M${wx-10} 203h20v5h-20Z`)+O(wx,184,7)+E(`M${wx-7} 203l3 -14M${wx+7} 203l-3 -14`,'h'))+G(`finger ${at(fx,228)} ${at(n+4,231)} ${at(bx,206)} 7`,B(`M${fx-8} 223C${fx-14} 197 ${fx-10} 180 ${fx+2} 178C${fx+14} 180 ${fx+16} 199 ${fx+8} 223Z`));
  return s+down(wx,176)+vibH(fx+2,160)}
D.violin=()=>side({});D.viola=()=>side({w:252,d:1.1,neck:212});D.cello=()=>side({w:268,d:2,neck:200,pin:20});D['double-bass']=()=>side({w:282,d:2.2,neck:190,pin:14});D['viola-da-gamba']=()=>side({w:262,d:1.8,neck:196,fret:1});
D.erhu=()=>B('M430 232h92v62h-92Z')+E('M430 240h92M430 286h92','h')+I('M118 254H470v7H118Z')+B('M118 257C96 252 92 268 104 274')+B('M150 240v30M176 240v30')+string(150,236,500,224,10,'stop 7')+B('M494 232l6 -8l6 8Z')+E('M506 226L528 262','l')+E('M218 257q12 -16 12 -31','l')+G('bow 0 -9',I('M398 218h20v5h-20Z')+O(408,199,7))+G('finger @230,232 @150,236 @500,224 7',B('M222 226C216 200 220 183 232 181C244 183 246 202 238 226Z'))+down(408,197)+vibH(232,158);
// ---- はじく弦（正面）
function lute({body,cx=440,hh=70,neck=[110,14],n=6,fr=12,hole=1,bridge,pluck,extra='',head='',heads=1,cy=222,tail,pick=0,h=8}){let s='';const nx=neck[0],nw=neck[1],bx=bridge;
  s+=body(cy)+(hole===1?O(cx-hh*.35,cy,hh*.27,'b f'):'')+extra;
  s+=head||(heads?B(`M${nx} ${cy-nw}L${nx-44} ${cy-nw-5}V${cy+nw+5}L${nx} ${cy+nw}Z`)+N(Math.ceil(n/2),i=>O(nx-10-i*13,cy-nw-10,3.4,'b i')+O(nx-10-i*13,cy+nw+10,3.4,'b i')):'');
  const end=cx-hh*.9;s+=B(`M${nx} ${cy-nw}H${end}V${cy+nw}H${nx}Z`);if(fr)s+=N(fr,i=>{const x=nx+(bx-nx)*(1-Math.pow(2,-(i+1)/12));return x<end?E(`M${f(x)} ${cy-nw}V${cy+nw}`,'h'):''});
  s+=E(`M${bx} ${cy-nw-9}V${cy+nw+9}`,'k');const g=n>1?(2*nw-6)/(n-1):0;s+=N(n,i=>{const y=cy-nw+3+i*g;return i==0?'':E(`M${nx} ${f(y)}H${tail||bx}`,'l')})+string(nx,cy-nw+3,bx,cy-nw+3,h,'stop 5 dot')+(tail?E(`M${bx} ${cy-nw+3}H${tail}`,'l'):'');
  const y=cy-nw+1;s+=G('hit 0 -11',pick==2?'':pick?B(`M${pluck-9} ${y-24}Q${pluck} ${y-30} ${pluck+9} ${y-24}L${pluck} ${y}Z`):B(`M${pluck-8} ${y-30}C${pluck-9} ${y-12} ${pluck-6} ${y-3} ${pluck} ${y}C${pluck+6} ${y-3} ${pluck+9} ${y-12} ${pluck+8} ${y-30}`));
  return pick==2?s:s+down(pluck,y-18)}
const eight=(x0,x1,a,b,w)=>cy=>B(sym([[x0,0],[x0+4,a*.62],[x0+(x1-x0)*.2,a],[x0+(x1-x0)*.42,w],[x0+(x1-x0)*.72,b],[x1-8,b*.62],[x1,0]],cy));
const drop=(x0,x1,b,k=.68)=>cy=>B(sym([[x0,9],[x0+(x1-x0)*.3,b*.55],[x0+(x1-x0)*k,b],[x1-10,b*.6],[x1,0]],cy));
D['acoustic-guitar']=()=>lute({body:eight(330,560,58,76,46),cx:430,hh:78,bridge:505,pluck:450,pick:1,extra:I('M432 262q24 6 40 -4q-6 -16 -20 -18Z')});
D['classical-guitar']=()=>lute({body:eight(340,555,54,70,43),cx:432,hh:74,bridge:500,pluck:452,neck:[118,17]});
D.ukulele=()=>lute({body:eight(360,530,42,56,35),cx:430,hh:56,bridge:492,pluck:440,neck:[190,12],n:4});
D['electric-guitar']=()=>lute({body:cy=>B(P(sm([[352,cy-12],[330,cy-52],[352,cy-62],[392,cy-46],[470,cy-62],[545,cy-52],[556,cy],[540,cy+58],[470,cy+62],[405,cy+46],[368,cy+56],[350,cy+44],[366,cy+16]],12,1),1)),cx:430,hh:60,hole:0,bridge:510,pluck:448,pick:1,neck:[96,13],extra:R(404,194,14,56)+R(462,194,14,56)+N(3,i=>O(500+i*15,270-i*7,4.5)),fr:16});
D['electric-bass']=()=>lute({body:cy=>B(P(sm([[372,cy-12],[322,cy-54],[346,cy-64],[400,cy-46],[480,cy-58],[556,cy-46],[566,cy],[552,cy+54],[480,cy+60],[412,cy+44],[366,cy+56],[352,cy+42],[378,cy+16]],12,1),1)),cx:440,hh:60,hole:0,bridge:530,pluck:466,neck:[70,12],n:4,extra:R(438,196,18,24)+R(446,224,18,24)+N(2,i=>O(512+i*16,272-i*8,5)),fr:16});
D.banjo=()=>lute({body:cy=>O(456,cy,78)+O(456,cy,70,'h')+N(16,i=>O(456+74*Math.cos(i*Math.PI/8),cy+74*Math.sin(i*Math.PI/8),2.4,'b i')),cx:456,hh:78,hole:0,bridge:496,pluck:452,neck:[104,13],n:5,tail:532,pick:1,extra:O(210,204,3.5,'b i')});
D.mandolin=()=>lute({body:drop(352,540,62),cx:438,hh:60,bridge:494,pluck:458,neck:[176,12],n:8,pick:1,tail:536});
D.bouzouki=()=>lute({body:drop(372,560,60),cx:456,hh:60,bridge:514,pluck:474,neck:[84,12],n:8,pick:1,fr:18,tail:556});
D.lute=()=>lute({body:drop(320,556,74,.66),cx:430,hh:70,bridge:512,pluck:462,neck:[150,20],n:9,fr:8,head:B('M150 202L142 206L132 292L150 296L160 242Z')+N(4,i=>E(`M133 ${222+i*18}h-14M150 ${230+i*17}h14`,'k'))});
D.oud=()=>lute({body:drop(312,558,78,.64),cx:432,hh:74,bridge:518,pluck:470,neck:[176,18],n:9,fr:0,pick:1,extra:O(378,188,10)+O(378,256,10),head:B('M176 204L168 208L156 296L174 300L186 240Z')+N(4,i=>E(`M156 ${224+i*18}h-14M175 ${232+i*17}h14`,'k'))});
D.biwa=()=>lute({body:drop(150,556,70,.76),cx:470,hh:20,hole:0,bridge:512,pluck:462,neck:[140,16],n:4,fr:0,extra:N(4,i=>R(196+i*42,200,9,44))+E('M412 188q12 -8 14 6M412 256q12 8 14 -6','k')+'',head:B('M140 206L130 210L106 284L122 288L150 238Z')+N(2,i=>E(`M112 ${246+i*18}h-16M134 ${250+i*17}h14`,'k')),pick:2})+G('hit 0 -9',B('M462 208L430 152H494Z'))+down(462,170);
D.shamisen=()=>lute({body:cy=>R(430,cy-52,112,104,'b f',14),cx:486,hh:50,hole:0,bridge:512,pluck:470,neck:[110,9],n:3,fr:0,tail:552,pick:2})+G('hit 0 -9',B('M470 215L436 159H504Z'))+down(470,176);
D.sitar=()=>lute({body:cy=>B(sym([[396,14],[430,50],[486,66],[540,48],[560,0]],cy)),cx:470,hh:60,hole:0,bridge:512,pluck:462,neck:[96,17],n:7,fr:18,pick:1,extra:O(150,262,24),tail:556});
D.harp=()=>{let s=E('M150 296Q170 316 330 306L520 292','k')+B('M176 300L486 130L500 146L206 312Z')+B(P(sm([[486,130],[440,124],[370,150],[300,128],[222,116],[196,130],[214,142],[290,150],[368,174],[450,146],[492,146]],10,1),1))+B('M196 128h16V306h-16Z');for(let i=0;i<17;i++){const t=i/16,x=226+t*236,yt=146+16*Math.sin(t*3.1)-6*t+(t>.45?6:0),yb=300-(x-206)*.555+4;s+=i<12?string(x,yt,x,yb,7,`only ${i} 12`):E(`M${f(x)} ${f(yt)}V${f(yb)}`,'l')}return s+G('follow 6 14.75 12',G('hit 11 0',B('M318 196c10 -14 30 -22 46 -22v14c-14 0 -30 8 -42 18Z')))+across_(420,540,105,420,67)};
D.koto=()=>B('M70 262Q290 212 520 258L520 282Q290 246 70 290Z')+E('M96 288v16M494 281v18','k')+E('M84 254L320 190','s')+string(320,190,508,252,12)+B('M320 190l-9 41h18Z')+N(3,i=>B(`M${150+i*56} ${222-i*5}l-6 ${18-i*2}h12Z`))+G('hit 0 -12',B('M466 214C470 202 490 202 494 214L484 246Z'))+down(480,198);
D.zither=()=>B('M96 180H470Q560 186 552 240Q540 290 440 288H96Z')+O(410,252,24)+N(14,i=>E(`M112 ${206+i*5.6}H${520-Math.abs(i-4)*3}`,'l'))+R(112,184,330,16)+N(16,i=>E(`M${f(112+330*(1-Math.pow(2,-(i+1)/12))*1.5)} 184v16`,'h'))+string(112,192,526,192,7,'stop 7 dot')+G('hit 0 -10',B('M478 162Q487 156 496 162L487 191Z'))+down(487,168);
// ---- 鍵盤のしくみ（横から）
const key=(x1=470,p=300)=>G(`press ${at(p,285)} -1.7`,B(`M90 270H${x1}V284H90Z`)+B(`M${p-9} 302L${p} 285L${p+9} 302Z`)+E('M90 270V284M214 270V284','l')+I('M90 268H214V273H90Z'));
// gap は、ハンマーが下から通るすき間
const kstring=(y=170,x0=150,x1=548,gap)=>string(x0,y,x1,y,9)+B(`M${x0-6} ${y+14}l6 -14l6 14Z`)+B(`M${x1-6} ${y+14}l6 -14l6 14Z`)+E(gap?`M${x0-20} ${y+16}H${gap[0]}M${gap[1]} ${y+16}H${x1+16}`:`M${x0-20} ${y+16}H${x1+16}`,'k');
const ktouch=()=>down(112,268);
D.harpsichord=()=>kstring()+G('raise 0 -7',R(438,150,13,118)+I('M438 180L426 176V182Z')+B('M424 150h12v10h-12Z'))+key(460)+ktouch();
D.clavichord=()=>kstring()+key(470)+G('raise 0 -4',R(446,214,8,56)+I('M443 214L450 176L457 214Z'))+N(3,i=>E(`M160 ${158+i*6}q20 6 34 0`,'k'))+ktouch();
D.clavinet=()=>kstring(196)+key(452,360)+R(150,284,10,2)+G('raise 0 -4',E('M176 270V218','s')+O(176,212,7,'b i'))+R(166,180,20,8)+N(2,i=>R(300+i*60,212,30,20))+N(6,i=>E(`M${512+i*5} 186q4 10 0 20`,'k'))+down(112,268);
D.piano=()=>kstring(162,150,548,[318,364])+key(430,280)+G('raise 0 -4',E('M420 270V240','s'))+G('strike @420,238 -20',B('M334 222L420 232V240L336 228Z')+B('M334 220V188h12V220Z')+B('M326 188Q340 142 354 188Z'))+G('raise 0 -8',B('M476 134h30v18l-6 9h-18l-6 -9Z')+E('M491 134V122','k'))+ktouch();
D.celesta=()=>S('M320 172Q400 152 480 172V182Q400 164 320 182Z')+B('M312 172H488V181H312Z')+O(336,190,4,'b i')+O(464,190,4,'b i')+R(312,200,176,54)+E('M320 208h160','h')+key(450)+E('M520 270V150Q520 134 500 134H430','s')+G('hit 0 -9',B('M420 149h20l-3 22h-14Z'))+E('M450 277H520','s')+ktouch();
D['electric-piano']=()=>S('M250 192Q400 176 520 178V206Q400 200 250 200Z')+G('tongue @250,196 1.6',I('M250 194H520V198H250Z'))+R(226,150,24,56)+B('M250 152H480V166H250Z')+R(530,186,34,20)+E('M564 196h12M536 180v32M544 180v32M552 180v32','l')+key(420)+G('raise 0 -4',E('M400 270V244','s'))+G('strike @400,244 -9',E('M400 244L350 238','s')+B('M340 206h18v34h-18Z'))+ktouch();
// ---- 管
const reed=(x,y)=>G(`tongue ${at(x+44,y)} 2.2`,B(`M${x} ${y+4}L${x+44} ${y-10}V${y+10}L${x} ${y+7}Z`)+I(`M${x+2} ${y+7}L${x+44} ${y+9}V${y+13}L${x+2} ${y+9}Z`));
const cane=(x,y,l=34)=>G(`tongue ${at(x+l,y)} 2.6`,B(`M${x} ${y-7}Q${x+l*.6} ${y-6} ${x+l} ${y-3}V${y+3}Q${x+l*.6} ${y+6} ${x} ${y+7}Z`)+E(`M${x} ${y}H${x+l*.5}`,'l'));
const cup=(x,y,k=1)=>G('jitter 1',B(`M${x} ${y-9*k}Q${x+12*k} ${y-8*k} ${x+16*k} ${y-3}H${x+32*k}V${y+3}H${x+16*k}Q${x+12*k} ${y+8*k} ${x} ${y+9*k}Z`));
const holes=(n,x0,x1,y,r=4)=>N(n,(i,t)=>G(`lit ${n-1-i} ${n} down`,O(x0+(x1-x0)*t,y,r,'b f')));
const keys=(n,x0,x1,y,h=12,sl=0)=>N(n,(i,t)=>{const x=x0+(x1-x0)*t;y-=i?sl:0;return G(`pad ${n-1-i} ${n} 4`,E(`M${f(x)} ${y}v${-h}`,'l')+E(`M${f(x-7)} ${y-h}h14`,'s'))});
const wind=(v,x=130,y=215)=>push(x,y)+shake(x,y,v);
const straight=({L,a,b,bell,mouth='reed',n=7,v=1,y=215,p=14,k=1})=>{const m=mouth=='reed'?44:mouth=='double'?34:32,x=130+m;return tube([[x,y],[x+L*.5,y],[x+L,y]],t=>a+(b-a)*t+(bell-b)*t**p)+(mouth=='reed'?reed(130,y):cane(130,y))+(k?keys(n,x+L*.14,x+L*.8,y-a-(b-a)*.14-1,12,(b-a)*.66/(n-1)):holes(n,x+L*.16,x+L*.8,y-(a+b)/4,4))+wind(v)};
D.clarinet=()=>straight({L:380,a:10,b:11,bell:32,v:0});D['eb-clarinet']=()=>straight({L:290,a:9,b:10,bell:27,v:0,n:7});
D.oboe=()=>straight({L:370,a:5,b:12,bell:22,mouth:'double'});D['soprano-saxophone']=()=>straight({L:350,a:7,b:24,bell:38,p:12});
D['oboe-damore']=()=>tube([[164,215],[300,215],[470,215],[520,215],[548,215]],t=>5+8*t+13*Math.exp(-(((t-.9)/.055)**2)))+cane(130,215)+keys(7,220,450,202)+wind(1);
D['english-horn']=()=>tube([[162,205],[190,196],[220,206],[250,215],[400,215],[540,215],[566,215]],t=>3.5+9*t+15*Math.exp(-(((t-.92)/.05)**2)))+cane(130,212)+keys(7,276,480,201)+wind(1);
D.hichiriki=()=>straight({L:200,a:10,b:13,bell:13,mouth:'double',n:7,k:0})+N(6,i=>E(`M${f(178+i*32)} 203v24`,'l'));
const curl=(pts,r,mouthY,extra='',v=1,m='reed')=>tube(pts,r)+(m=='reed'?reed(130,mouthY):m=='double'?cane(130,mouthY):cup(130,mouthY))+extra+wind(v,130,mouthY);
const pads=(x,ys,r=8)=>ys.map((y,i)=>G(`lit ${ys.length-1-i} ${ys.length} down`,O(x,y,r))).join('');
D['alto-saxophone']=()=>curl([[174,180],[220,172],[262,172],[284,196],[290,240],[300,288],[330,304],[358,284],[366,232],[372,176]],t=>6+19*t+18*t**9,180,pads(287,[206,226,246,266],8));
D['tenor-saxophone']=()=>curl([[174,182],[214,176],[232,150],[262,142],[282,164],[290,230],[302,290],[336,308],[366,286],[376,226],[384,160]],t=>6+21*t+22*t**9,182,pads(288,[194,216,238,260],9));
D['baritone-saxophone']=()=>curl([[174,186],[206,184],[222,160],[252,146],[274,166],[262,192],[238,176],[262,140],[296,136],[312,170],[318,238],[332,292],[370,308],[404,284],[414,222],[424,150]],t=>6+23*t+26*t**10,186,pads(316,[196,220,244,268],9));
D['bass-clarinet']=()=>curl([[174,186],[210,184],[226,160],[254,150],[272,170],[272,230],[274,286],[298,306],[324,288],[330,250]],t=>7+4*t+22*t**8,186,pads(272,[196,214,232,250,268],6),0);
D['contrabass-clarinet']=()=>curl([[174,190],[204,188],[214,150],[250,132],[280,150],[282,220],[286,284],[312,304],[338,280],[340,180],[366,144],[394,176],[398,250],[424,286],[450,254],[456,196]],t=>7+6*t+24*t**11,190,pads(283,[176,196,216,236,256],6),0);
D.bassoon=()=>curl([[164,196],[200,186],[230,160],[262,150],[276,172],[280,240],[286,294],[306,308],[326,292],[330,220],[334,150],[336,112]],t=>3+11*t,200,pads(279,[196,216,236,256],6)+pads(331,[180,206,232],6),1,'double');
D.contrabassoon=()=>curl([[164,204],[196,196],[222,164],[252,150],[270,170],[272,240],[276,294],[298,308],[320,292],[322,170],[344,132],[368,160],[370,280],[394,306],[418,280],[420,170],[448,134],[476,164],[480,236]],t=>3+15*t,208,pads(271,[190,210,230,250],6)+pads(321,[190,216,242],6)+pads(369,[190,220,250],6),1,'double');
// 空気が縁に当たる管
const across=({x0=110,L=430,r=11,hx=60,n=9,v=1,wood,kk=1})=>{const y=228,x=x0+hx;return tube([[x0,y],[x0+L/2,y],[x0+L,y]],()=>r)+E(`M${x0} ${y-r-2}V${y+r+2}M${x0+hx*.45} ${y-r}v${2*r}`,'s')+(wood?N(9,i=>E(`M${f(x0+L*.2+i*L*.085)} ${y-r}v${2*r}`,'l')):'')+O(x,y-r+2,11,'b f',4)+(kk?keys(n,x+L*.24,x0+L*.94,y-r-1,9):holes(n,x+L*.3,x0+L*.86,y-r/3,4.5))+B(`M${x-34} ${y-46}C${x-22} ${y-34} ${x-14} ${y-30} ${x-2} ${y-27}C${x-12} ${y-22} ${x-20} ${y-14} ${x-30} ${y-12}`)+upright(x,y-r-38,124)+vibH(x+124,162,v)};
D.flute=()=>across({});D.piccolo=()=>across({x0:160,L:240,r:8,hx:44,n:6});D['alto-flute']=()=>across({x0:80,L:480,r:14,hx:66});D.shinobue=()=>across({x0:130,L:340,r:12,hx:70,n:7,wood:1,kk:0});
D['bass-flute']=()=>{const y=236;return tube([[250,190],[180,190],[130,192],[112,212],[134,234],[200,236],[400,236],[560,236]],()=>14)+E('M250 175V205','s')+O(210,178,11,'b f',4)+keys(8,280,530,y-15,9)+B('M176 142C188 154 196 158 208 161C198 166 190 174 180 176')+upright(210,154,112,76)+vibH(340,162)};
D.recorder=()=>B('M130 212L176 201V229L130 222Z')+tube([[176,215],[330,215],[520,215]],t=>13-4*t+7*t**16)+B('M196 201h20l8 10h-28Z')+holes(7,276,478,211,4.5)+E('M262 201v28M470 206v20','k')+wind(1);
D.shakuhachi=()=>tube([[130,215],[300,215],[440,217],[520,226],[548,236]],t=>15-2*t+9*t**5)+B('M130 199L142 199L130 215Z')+N(5,i=>E(`M${190+i*66} 199q5 16 0 32`,'k'))+holes(4,262,442,213,6)+wind(1);
D['pipe-organ']=()=>{let s='';const h=[178,160,142,128,114,100,88,78,68,60];h.forEach((H,i)=>{const x=176+i*36,w=15-i*.8,b=270;s+=B(`M${x-w} ${b-24}V${b-24-H*.9}H${x+w}V${b-24}L${x+3} ${b}H${x-3}Z`)+G(`one ${i} 10`,S(`M${x-w} ${b-24}V${b-24-H*.9}H${x+w}V${b-24}L${x+3} ${b}H${x-3}Z`))+E(`M${x-w} ${b-24}V${b-24-H*.9}H${x+w}V${b-24}L${x+3} ${b}H${x-3}Z`)+I(`M${x-w*.6} ${b-34}H${x+w*.6}V${b-27}H${x-w*.6}Z`)});return s+R(150,270,378,34)+E('M137 281l8 6l-8 6','g')+across_(60,132,287,60,238)+vibH(506,152,0)};
// ---- 金管
const valves=(x,y,n=3,h=74,g=25)=>N(n,i=>R(x+i*g,y,17,h,'b f',4)+G(`valve ${i} 9`,E(`M${x+i*g+8.5} ${y}v-14M${x+i*g+1} ${y-14}h15`,'s')));
const brass=(pts,r,y,ex,k=1)=>curl(pts,r,y,ex,1,'cup');
const loop=(a,b,x,yl,yr,g=36)=>[[162,yl],[a*.5+81,yl],[a-20,yl],[a,yl+g*.18],[a+8,yl+g*.5],[a,yl+g*.82],[a-20,yl+g],[(a+b)/2,yl+g],[b+20,yl+g],[b,yl+g*.72],[b-8,(yl+g+yr)/2],[b,yr+8],[b+22,yr],[(b+x)/2,yr],[x-40,yr],[x,yr]];
D.trumpet=()=>brass(loop(450,222,552,222,190),t=>5+34*t**22,222,valves(296,178,3,88));
D.cornet=()=>brass(loop(420,226,520,226,186,44),t=>5+2*t+32*t**15,226,valves(290,176,3,96));
D.flugelhorn=()=>brass(loop(430,216,550,224,184,46),t=>5+6*t+40*t**9,224,valves(290,174,3,100));
D['piccolo-trumpet']=()=>brass(loop(370,214,450,222,194,30),t=>5+24*t**16,222,valves(250,180,4,80,23));
const bone=(o={})=>G('tele 452 @380,0',brass([[162,214],[300,214],[520,214],[552,218],[560,234],[552,250],[520,254],[300,254],[206,254],[180,248],[170,216],[180,182],[206,176],[320,176],[370,176],[430+(o.x||0),176]],t=>5+(o.m||1)*t+(o.b||42)*t**(o.p||16),214,E('M250 207v54','s')+E('M460 207v54','s')+(o.v?O(236,176,15)+O(236,176,7,'l'):'')));
D.trombone=()=>bone();D['alto-trombone']=()=>bone({x:-30,b:33});D['bass-trombone']=()=>bone({b:50,m:2,x:10,p:14,v:1});
D.horn=()=>{const p=[[162,178],[230,170],[290,146]];for(let i=0;i<=26;i++){const q=-1.75+i*.42,r=i<20?70-i*.2:66+(i-19)*3;p.push([352+r*Math.cos(q),222+r*Math.sin(q)])}p.push([440,272],[486,284],[520,288]);return brass(p,t=>4.5+3*t+36*t**20,182,valves(318,196,3,44,22))};
const up=(o)=>brass([[162,186],[214,186],[250,192],[262,216],[262,262],[282,284],[306,264],[308,190],[334,160],[362,186],[364,254],[342,290],[290,308],[226+(o.w||0),300],[206,262],[204+(o.t||0),190],[202+(o.t||0),o.top||118]],t=>5+(o.m||12)*t+(o.b||30)*t**12,186,valves(o.vx||274,204,o.n||3,56,22));
const upr=(o)=>brass([[162,214],[208,210],[244,216],[258,244],[272,268],[292,252],[296,196],[318,170],[340,196],[342,262],[366,298],[410,304],[446,282],[452,226],[452+(o.t||0),160],[452+(o.t||0)*1.5,o.top||116]],t=>5+(o.m||13)*t+(o.b||34)*t**11,214,valves(o.vx||262,190,o.n||3,56,22));
D['baritone-horn']=()=>upr({m:9,b:28});D.euphonium=()=>upr({m:15,b:36});D.tuba=()=>upr({m:23,b:44,n:4,vx:252});D['wagner-tuba']=()=>upr({m:9,b:22,t:18,vx:262});
D.sousaphone=()=>{const p=[[162,214],[212,210],[250,226]];for(let i=0;i<=15;i++){const q=2.7-i*.42;p.push([356+88*Math.cos(q),224+76*Math.sin(q)])}p.push([318,146],[372,122],[430,126],[494,152]);return brass(p,t=>5+17*t+46*t**13,214,valves(300,196,3,54,22))};
// ---- 金属の舌
const bellows=(x0,x1,y0,y1,n)=>{const t=[],b=[];for(let i=0;i<=n*2;i++){const x=x0+(x1-x0)*i/(n*2),k=i%2?-9:0;t.push([x,y0+k]);b.unshift([x,y1-k])}return S(P(t.concat(b),1))+E(P(t.concat(b),1))+N(n*2-1,i=>{const x=x0+(x1-x0)*(i+1)/(n*2);return E(`M${f(x)} ${y0+(i%2?0:-9)}V${y1-(i%2?0:-9)}`,'h')})};
const pull=(x,y)=>E(`M${x-52} ${y-5}l-7 5l7 5M${x+52} ${y-5}l7 5l-7 5`,'g')+across_(x-46,x+46,y,x,y-42,'middle');
const whites=(x,y,w,h,n)=>R(x,y,w,h)+N(n-1,i=>E(`M${x} ${f(y+h*(i+1)/n)}h${w}`,'l'))+N(n-1,i=>i%7==2||i%7==6?'':I(`M${x} ${f(y+h*(i+1)/n-3)}h${w*.58}v6h${-w*.58}Z`));
const tongue=(x,y,v)=>R(x,y+14,120,10)+S(`M${x+16} ${y+13}Q${x+70} ${y+12} ${x+108} ${y-8}V${y+34}Q${x+70} ${y+16} ${x+16} ${y+15}Z`)+I(`M${x+8} ${y+8}h16v6h-16Z`)+G(`tongue ${at(x+16,y+13)} 9`,E(`M${x+16} ${y+13}H${x+108}`,'s'))+vibH(x+60,y-20,v);
D.accordion=()=>G('squeeze @214,0 @372,0',bellows(214,372,146,304,8)+R(110,138,104,174,'b f',10)+N(24,i=>O(134+(i%4)*19,160+Math.floor(i/4)*26,4,'b i')))+R(372,138,62,174,'b f',10)+whites(434,146,34,158,14)+G('board @434,146 @468,304 14 v','')+pull(293,126)+tongue(478,206,0);
D.bandoneon=()=>G('squeeze @196,0 @386,0',bellows(196,386,166,298,11)+R(116,160,80,144)+N(15,i=>O(134+(i%3)*22,180+Math.floor(i/3)*25,5)))+R(386,160,72,144)+N(15,i=>G(`lit ${i} 15`,O(402+(i%3)*20,180+Math.floor(i/3)*25,5)))+pull(290,140)+tongue(478,206,0);
D.harmonica=()=>R(170,184,330,64,'b f',12)+E('M170 206H500M170 226H500','l')+N(10,i=>G(`lit ${i} 10`,R(188+i*30,209,20,14)))+G('follow 4 30 10',S('M310 184q8 -22 16 0Z'))+wind(1,160,216)+R(300,268,130,8)+S('M316 267Q370 266 418 252V286Q370 276 316 277Z')+G('tongue @316,267 8',E('M316 267H418','s'));
D.melodica=()=>tube([[132,206],[170,206],[206,214]],()=>6)+R(206,176,330,34,'b f',6)+R(206,210,330,78)+N(18,i=>E(`M${f(206+330*(i+1)/19)} 210v78`,'l'))+N(18,i=>i%7==2||i%7==6?'':I(`M${f(206+330*(i+1)/19-4)} 210h8v46h-8Z`))+G('board @206,210 @536,288 19 h','')+S('M330 194Q380 192 424 180V206Q380 198 330 198Z')+G('tongue @330,194 8',E('M330 194H424','s'))+wind(1,130,206);
D['reed-organ']=()=>'<g transform="translate(-40 0)">'+G('board @170,158 @500,186 18 h','')+R(170,132,330,54)+N(17,i=>E(`M${f(170+330*(i+1)/18)} 158v28`,'l'))+E('M170 158H500','k')+N(17,i=>i%7==2||i%7==6?'':I(`M${f(170+330*(i+1)/18-4)} 158h8v16h-8Z`))+R(190,186,16,116)+R(464,186,16,116)+'<g data-m="squeezey @0,214 @0,262">'+bellows(230,440,214,262,8)+B('M250 304L316 284L320 290L256 310Z')+B('M354 304L420 284L424 290L360 310Z')+E('M286 276V262M390 276V262','l')+'</g></g>'+upright(84,262,176,132)+tongue(474,206,0);
D.sho=()=>{const h=[120,132,146,158,164,158,146,132,120,132,146,158,164];return N(13,i=>{const x=262+i*13;return B(`M${x} 262V${262-h[i]*.86}h11V262Z`)+G(`one ${i} 13`,S(`M${x} 262V${262-h[i]*.86}h11V262Z`))+E(`M${x} 262V${262-h[i]*.86}h11V262Z`)+O(x+5.5,240-(i%3)*8,2,'b i')})+E('M258 206H436','k')+B('M250 262H446Q442 306 348 308Q254 306 250 262Z')+B('M262 282L176 276V292L268 298Z')+push(168,284)+tongue(466,220,0)};
// ---- 太鼓
const skin=(cx,y,r,h=9,v='')=>G(`skin ${at(cx,y)} ${r} ${h} ${v}`,'');
const shell=({cx=300,y=190,r=90,h=90,lug=6,stand='',low=1,inn=''})=>B(vsym([[y,r],[y+h,r]],cx,0))+R(cx-r-4,y-2,2*r+8,8)+(low?R(cx-r-4,y+h-8,2*r+8,8):'')+N(lug,(i,t)=>{const x=cx-r*Math.cos(Math.PI*(.08+.84*t));return E(`M${f(x)} ${y+6}V${y+h-8}`,'l')+R(x-3,y+h*.42,6,h*.16,'b f',2)})+inn+stand+skin(cx,y-2,r);
const legs=(cx,r,y)=>E(`M${cx-r} ${y-60}V${y}M${cx+r} ${y-60}V${y}M${cx-r} ${y}h-9M${cx+r} ${y}h9`,'s');
const hit=(x,y,o)=>stick(x,y,o)+down(x,y-(o?.r?o.r*2:4));
D['snare-drum']=()=>shell({y:212,r:104,h:62,lug:7,stand:G('jitter 1.4',N(9,i=>E(`M206 ${274+i*1.6}H394`,i%2?'h':'l')))+E('M300 288V310M250 310H350','s')})+hit(300,208,{r:4});
D['tom-tom']=()=>shell({y:196,r:78,h:92})+hit(300,192,{r:4});
D['floor-tom']=()=>legs(300,104,310)+shell({y:178,r:100,h:112})+hit(300,174,{r:4});
D['bass-drum']=()=>B('M250 144H420V304H250Z')+R(242,140,10,168)+R(418,140,10,168)+N(5,i=>E(`M252 ${166+i*30}H418`,'l'))+skin(246,224,80,20,'v')+G('swing @196,304 -1',E('M196 304L236 226','s')+B('M228 214h14v22h-14Z'))+B('M120 306L200 292L202 300L122 312Z')+down(150,300)+E('M262 304l-14 10M408 304l14 10','s');
D['orchestral-bass-drum']=()=>B('M262 130H350V292H262Z')+E('M350 130V292','s')+skin(262,211,81,22,'v')+R(258,126,10,170)+R(345,126,10,170)+N(4,i=>E(`M268 ${152+i*38}H345`,'l'))+E('M280 296L240 312M332 296L372 312','s')+G('swing @158,262 -1',E('M250 208L158 262','s')+O(242,212,17,'b f',14))+E('M225 172l7 6l-7 6','g')+across_(120,220,178,120,132);
D.rototom=()=>R(228,196,164,8)+skin(310,195,80)+B('M236 204L300 246H320L384 204')+E('M268 204L304 246M352 204L316 246','l')+R(296,246,28,14)+E('M310 260V310M280 310H340','s')+hit(310,193,{r:4});
D.timpani=()=>B(vsym([[190,112],[214,110],[250,92],[280,52],[294,12]],300))+R(182,184,236,9)+skin(300,184,112,10)+N(6,i=>E(`M${194+i*42.4} 193v16`,'k'))+E('M212 226L230 304M388 226L370 304M222 304H378','s')+B('M286 304L340 298L344 304L292 312Z')+hit(268,182,{r:9,soft:1});
D.taiko=()=>B(vsym([[170,74],[200,94],[232,100],[264,94],[294,74]],300))+E('M226 170V294M374 170V294','h')+N(9,(i,t)=>O(232+t*136,180,2.6,'b i')+O(232+t*136,284,2.6,'b i'))+skin(300,169,74)+E('M198 312L226 268M402 312L374 268M190 312H410','s')+hit(300,166,{r:5});
D.conga=()=>B(vsym([[178,58],[206,68],[236,70],[272,56],[308,42]],300))+R(238,174,124,8)+N(4,i=>E(`M${252+i*32} 182v26`,'k'))+E('M234 216H366M243 276H357','h')+skin(300,174,60)+palm(296,170)+down(296,164);
D.bongos=()=>[[250,54],[366,42]].map(([x,r])=>B(vsym([[206,r],[268,r-9]],x,0))+R(x-r-3,202,2*r+6,8)+N(3,(i,t)=>E(`M${f(x-r*.7+t*r*1.4)} 210v40`,'k'))+skin(x,202,r,7)).join('')+R(297,224,29,16)+palm(246,198)+down(246,192);
D.djembe=()=>B(vsym([[172,72],[196,70],[226,44],[250,28],[280,32],[308,46]],300))+N(9,(i,t)=>E(`M${f(232+t*136)} 178L${f(262+t*76)} 232`,'l')+(i<8?E(`M${f(232+t*136)} 178L${f(262+(t+.125)*76)} 232`,'h'):''))+R(226,168,148,8)+skin(300,168,72)+palm(296,164)+down(296,158);
D['frame-drum']=()=>B('M190 206H410V232H190Z')+skin(300,205,110,11)+N(8,(i,t)=>O(206+t*188,216,2.2,'b i'))+palm(296,202)+down(296,196);
D.tambourine=()=>B('M200 206H400V240H200Z')+skin(300,205,100,9)+N(4,i=>{const x=226+i*50;return R(x-15,214,30,18)+E(`M${x-11} 220q11 -4 22 0M${x-11} 226q11 4 22 0`,'s')})+palm(296,202)+down(296,196);
D.tabla=()=>B(vsym([[196,48],[230,54],[300,60]],236))+B(vsym([[200,66],[232,84],[272,78],[304,40]],392))+N(5,(i,t)=>E(`M${194+t*84} 202L${184+t*104} 294`,'l'))+N(6,(i,t)=>E(`M${332+t*120} 206L${318+t*148} 250`,'l'))+R(184,190,104,8)+R(322,194,140,8)+skin(236,190,50,7)+skin(392,194,68,7)+O(236,189,18,'b i',4)+O(376,193,20,'b i',4)+G('hit 0 -10',B('M224 186C222 168 240 150 262 142L274 152C254 162 244 172 238 188Z'))+down(228,180);
D['talking-drum']=()=>B(sym([[190,58],[226,46],[300,20],[374,46],[410,58]],232))+N(9,(i,t)=>{const y=180+t*104,m=226+t*12;return E(`M194 ${f(y)}Q300 ${f(m+(t-.5)*26)} 406 ${f(y)}`,'l')})+E('M410 174V290','s')+skin(190,232,58,18,'v')+G('swing @146,150 1',E('M186 214Q150 192 146 150','s')+E('M186 214l-12 8','s'))+down(146,162)+B('M306 292q-14 -12 4 -22h70q18 8 6 24Z');
D.tsuzumi=()=>B(sym([[196,40],[226,30],[270,14],[330,14],[374,30],[404,40]],230))+N(7,(i,t)=>E(`M194 ${178+t*104}L300 ${222+t*16}L406 ${178+t*104}`,'k'))+skin(190,230,62,18,'v')+R(186,166,9,128)+R(405,166,9,128)+G('hit -14 0',B('M118 246C136 236 156 232 182 230V240C162 244 142 252 126 262Z'))+E('M167 202l7 6l-7 6','g')+across_(80,162,208,80,160);
// ---- 薄い金属の板
const plate=(cx,y,r,c=20,bell=22,flip=1)=>{const h=[];const top=x=>{const u=Math.abs(x)/r;return -c*(1-u*u)-(Math.abs(x)<bell?flip&&10*Math.sqrt(1-(x/bell)**2):0)};const a=[];for(let i=0;i<=60;i++){const x=-r+2*r*i/60;a.push([cx+x,y+flip*top(x)])}const g=a.map((p,i)=>{const u=Math.abs(i-30)/30;return[p[0],p[1]-8*u*u]}).concat(a.map((p,i)=>{const u=Math.abs(i-30)/30;return[p[0],p[1]+8*u*u]}).reverse());return G(`rock ${at(cx,y-flip*c)}`,S(P(g,1))+E(P(a),'s t'))};
const pole=(x,y)=>E(`M${x} ${y}V300M${x} 268L${x-44} 312M${x} 268L${x+44} 312`,'s')+O(x,y-2,5,'b i');
D['crash-cymbal']=()=>pole(320,166)+plate(320,200,130)+stick(214,192,{a:-2.5,l:86})+upright(214,172,124);
D['ride-cymbal']=()=>pole(320,172)+plate(320,206,164,20,28)+hit(248,190,{r:4,a:-2.5});
D['hi-hat']=()=>E('M320 132V300M320 268L280 312M320 268L360 312','s')+plate(320,212,112,16,22)+plate(320,214,112,16,22,-1)+B('M196 306L268 296L270 303L198 312Z')+hit(258,200,{r:4,a:-2.5});
D.cymbals=()=>G('hit -16 0',`<g transform="rotate(68 250 220)">${plate(250,232,96,16,20)}</g>`+B('M176 214q-22 -14 -40 4q14 22 44 12Z')+E('M180 217L254 223','k'))+G('hit 16 0',`<g transform="rotate(-68 350 220)">${plate(350,232,96,16,20)}</g>`+B('M424 214q22 -14 40 4q-14 22 -44 12Z')+E('M420 217L346 223','k'))+E('M175 144l7 6l-7 6','g')+across_(70,170,150,70,104);
D['tam-tam']=()=>E('M226 312V128H446V312M206 312H246M426 312H466M290 128L304 146M382 128L368 146','s')+G('wobble @336,128 3',O(336,216,80)+S(P(N2(60,i=>[336+80*Math.cos(i/60*6.283),216+80*Math.sin(i/60*6.283)]),1))+O(336,216,68,'h')+S(P(N2(60,i=>[336+34*Math.cos(i/60*6.283),216+34*Math.sin(i/60*6.283)]),1)))+G('swing @190,262 -1',E('M322 224L190 262','s')+O(312,226,17,'b f',14))+E('M205 178l7 6l-7 6','g')+across_(92,200,184,92,138);
function N2(n,g){return Array.from({length:n},(_,i)=>g(i))}
// ---- 棒と板
const bars=({n,x0=110,x1=540,w=.72,t=12,y=196,tubes=0,box=0,fan=0,m={r:7}})=>{const p=(x1-x0)/n,k=Math.floor(n*.34);let s=N(n,i=>{const x=x0+i*p+p*(1-w)/2,W=p*w,L=tubes?tubes*Math.pow(2,-i/n*1.7):0;return(tubes?B(`M${f(x+2)} ${y+t+7}H${f(x+W-2)}V${f(y+t+7+L)}H${f(x+2)}Z`)+G(`one ${i} ${n}`,S(`M${f(x+2)} ${y+t+7}H${f(x+W-2)}V${f(y+t+7+L)}H${f(x+2)}Z`))+(fan?G(`fan ${at(x+W/2,0)}`,E(`M${f(x+4)} ${y+t+15}H${f(x+W-4)}`,'s')):''):'')+G(`bar ${i} ${n}`,R(x,y,W,t)+G(`one ${i} ${n}`,S(`M${f(x)} ${y}h${f(W)}v${t}h${f(-W)}Z`)))});s+=E(`M${x0-10} ${y+t+4}H${x1+10}`,'k');if(box)s+=R(x0-14,y+t+6,x1-x0+28,box);const X=x0+k*p+p/2;return s+G(`follow ${k} ${f(p)} ${n}`,stick(X,y,m))+down(X,y-(m.r?m.r*2:4))};
const frame=(a,b,y=204)=>E(`M${a} ${y}V310M${b} ${y}V310M${a-14} 310h28M${b-14} 310h28`,'s');
D.marimba=()=>frame(98,552)+bars({n:15,tubes:92,t:13});D.xylophone=()=>frame(130,520)+bars({n:15,x0:142,x1:508,tubes:46,t:15,m:{r:5}});D.vibraphone=()=>frame(108,542)+bars({n:13,x0:120,x1:530,tubes:78,t:9,fan:1})+E('M240 308H410','k');D.glockenspiel=()=>bars({n:17,x0:160,x1:500,t:9,y:214,box:34,m:{r:4}});
D['tubular-bells']=()=>E('M170 312V128H486V312M150 312H190M466 312H506','s')+N(12,i=>{const x=190+i*24,h=166*Math.pow(2,-i/22);return G(`bell ${i} 12 ${at(x+7,128)}`,E(`M${x+7} 128V138`,'l')+R(x,138,14,h,'b f',3)+G(`one ${i} 12`,S(`M${x} 138h14v${f(h)}h-14Z`)))})+G('follow 2 24 12',G('swing @128,184 -1',E('M226 148L128 184','s')+B('M232 138l14 8l-8 14l-14 -8Z')))+upright(100,230,172,128);
D.triangle=()=>G('wobble @316,126 7',E('M316 132V150','l')+S('M318 134L222 300H406L338 170L326 180L378 284H250L326 154Z')+E('M318 150L236 292H392L330 176','w4'))+G('swing @150,208 -1',E('M150 208L262 246','s t'))+upright(150,194,124);
D['wood-block']=()=>S('M206 188Q310 170 414 188V202Q310 188 206 202Z')+B('M206 196H414V270H206Z')+R(222,216,192,12)+E('M206 250H414','h')+hit(300,194,{r:7});
D.castanets=()=>B('M190 246Q204 304 300 306Q392 300 398 240Q300 226 190 246Z')+S('M196 243Q300 216 396 233Q300 224 196 243Z')+E('M398 226q26 -8 34 6q-8 16 -34 8','k')+G('swing @400,232 1',B('M190 238Q200 176 300 172Q390 176 398 226Q300 214 190 238Z')+B('M250 176C248 158 262 146 280 146C298 146 306 158 302 173'))+upright(150,232,150,112);
D.steelpan=()=>B('M190 178H430V282H190Z')+S('M190 178Q310 262 430 178Q310 294 190 178Z')+E('M190 178Q310 270 430 178','s')+N(5,i=>{const x=226+i*42,y=[212,226,232,226,212][i];return E(`M${x-14} ${y-3}q14 -9 28 0`,'s')})+R(184,172,252,9)+E('M206 282V312M414 282V312','s')+hit(268,222,{r:5});
D.handpan=()=>B('M170 226C200 168 268 156 310 156C352 156 420 168 450 226C420 276 352 288 310 288C268 288 200 276 170 226Z')+E('M170 226H450','s')+S('M284 158q26 -24 52 0Z')+E('M284 158q26 -22 52 0','s')+N(4,i=>O([222,258,362,398][i],[196,178,178,196][i],12,'l',5))+O(310,287,26,'b f',4)+palm(392,190)+down(388,184);
const LIFT={'double-bass':14,cello:8,tuba:12,'baritone-saxophone':10,'tenor-saxophone':6,horn:16,'viola-da-gamba':4,euphonium:6};
const base=extra=>spot('volund.output',396,338,508,338,396,362,'left')+spot('room',560,338,692,338,560,362,'left')+(extra=='vibrato'?'':spot(extra,60,338,280,338,60,362,'left'));
// 図を、直線の点だけの SVG に直す。読む側は M・L・Z と 0.1 刻みの数だけ分かればよい
function flat(d,m){const o=[];let c=[],p=[0,0],s=[0,0],k='',i=0;const q=d.match(/[a-zA-Z]|-?[\d.]+(?:e-?\d+)?/g),n=()=>+q[i++];
  const put=(x,y)=>{p=[x,y];c.push(p)},end=z=>{if(c.length>1)o.push([c,z]);c=[]};
  const curve=(g,len)=>{const n=Math.max(2,Math.min(40,Math.ceil(Math.sqrt(len)*1.1)));for(let j=1;j<=n;j++)c.push(g(j/n));p=c[c.length-1]};
  while(i<q.length){if(/[a-zA-Z]/.test(q[i]))k=q[i++];const r=k==k.toLowerCase()?p:[0,0];switch(k.toUpperCase()){
    case'M':end(0);{const x=n()+r[0],y=n()+r[1];put(x,y);s=[x,y]}k=k=='m'?'l':'L';break;
    case'L':{const x=n()+r[0],y=n()+r[1];put(x,y)}break;case'H':put(n()+r[0],p[1]);break;case'V':put(p[0],n()+r[1]);break;
    case'Q':{const a=p,b=[n()+r[0],n()+r[1]],e=[n()+r[0],n()+r[1]];curve(t=>[0,1].map(z=>(1-t)**2*a[z]+2*t*(1-t)*b[z]+t*t*e[z]),Math.hypot(b[0]-a[0],b[1]-a[1])+Math.hypot(e[0]-b[0],e[1]-b[1]))}break;
    case'C':{const a=p,b=[n()+r[0],n()+r[1]],g=[n()+r[0],n()+r[1]],e=[n()+r[0],n()+r[1]];curve(t=>[0,1].map(z=>(1-t)**3*a[z]+3*t*(1-t)**2*b[z]+3*t*t*(1-t)*g[z]+t**3*e[z]),Math.hypot(b[0]-a[0],b[1]-a[1])+Math.hypot(g[0]-b[0],g[1]-b[1])+Math.hypot(e[0]-g[0],e[1]-g[1]))}break;
    case'Z':end(1);p=s;break;default:throw Error(k+' は使えない')}}end(0);return o.map(([c,z])=>[c.map(m),z])}
const STYLE={b:['n',1.8,0],l:['n',1.1,0],h:['n',1.3,1],s:['n',2.6,0],g:['n',1.6,1],k:['n',3,0],w4:['n',4,0]};
// 図ごと上へずらしても、つまみと名前は、上の行の線に重ねない
const low=k=>{let i=0;return k.replace(/@([\d.]+),([\d.]+)/g,(_,x,y)=>`@${x},${f(Math.max(+y,i++<2?105:67))}`)};
function simplify(svg){const out=[],stack=[[p=>p,0]];
  for(const[,close,tag,rest]of svg.matchAll(/<(\/?)(\w+)([^>]*?)\/?>/g)){
    if(close){const[,open]=stack.pop();if(open)out.push('</g>');continue}
    const a=Object.fromEntries([...rest.matchAll(/([\w-]+)="([^"]*)"/g)].map(x=>[x[1],x[2]])),[m]=stack[stack.length-1];
    const args=s=>s.replace(/@(-?[\d.]+),(-?[\d.]+)/g,(_,x,y)=>'@'+m([+x,+y]).map(f).join(',')).trim().replace(/ +/g,' ');
    if(tag=='g'){let next=m;if(a.transform){const[,k,v]=a.transform.match(/(\w+)\((.*)\)/),n=v.split(/[ ,]+/).map(Number);
        next=k=='translate'?p=>m([p[0]+n[0],p[1]+n[1]]):p=>{const q=n[0]*Math.PI/180,x=p[0]-n[1],y=p[1]-n[2];return m([n[1]+x*Math.cos(q)-y*Math.sin(q),n[2]+x*Math.sin(q)+y*Math.cos(q)])}}
      const own=a['data-m']?`<g data-m="${args(a['data-m'])}">`:a['data-k']?`<g data-k="${low(args(a['data-k']))}">`:'';if(own)out.push(own);stack.push([next,!!own]);continue}
    let d=a.d;if(d==='')continue;if(tag=='rect'){const[x,y,w,h]=[a.x,a.y,a.width,a.height].map(Number),r=Math.min(+a.rx,w/2,h/2);d=r?`M${x+r} ${y}h${w-2*r}q${r} 0 ${r} ${r}v${h-2*r}q0 ${r} ${-r} ${r}h${2*r-w}q${-r} 0 ${-r} ${-r}v${2*r-h}q0 ${-r} ${r} ${-r}Z`:`M${x} ${y}h${w}v${h}h${-w}Z`}
    if(tag=='ellipse'){const[x,y,r,q]=[a.cx,a.cy,a.rx,a.ry].map(Number),n=Math.max(10,Math.ceil(Math.sqrt(Math.max(r,q))*7));d=P(Array.from({length:n},(_,i)=>[x+r*Math.cos(i/n*2*Math.PI),y+q*Math.sin(i/n*2*Math.PI)]),1)}
    const lines=flat(d,m).map(([c,z])=>P(c.filter((p,i)=>!i||f(p[0])!=f(c[i-1][0])||f(p[1])!=f(c[i-1][1])),z)).join('');
    if(a['data-m']){out.push(`<path data-m="${args(a['data-m'])}" d="${lines}" fill="none"/>`);continue}
    const c=(a.class||'').split(' '),line=c.map(x=>STYLE[x]).filter(Boolean),fill=a.fill=='var(--shade)'?'#ccc':a.fill=='var(--ink)'||c.includes('i')?'#111':c.includes('f')?'#fff':'none';
    const w=c.includes('t')?3.4:line.length?Math.max(...line.map(x=>x[1])):0,grey=line.some(x=>x[2]);
    out.push(`<path d="${lines}" fill="${fill}"${w?` stroke="${grey?'#888':'#111'}" stroke-width="${w}"`:''}/>`)}
  return out.join('\n')}
if(require.main===module){const fs=require('fs'),path=require('path'),root=path.resolve(__dirname,'../../../instruments'),out=path.join(__dirname,'pictures');
  for(const id of Object.keys(D)){const own=path.join(root,id,'keisan.rs'),held=id!='piano'&&/\.\.(cycle\(|live\(&bows::)/.test(fs.readFileSync(own,'utf8'));
    const extra=held?'vibrato':id=='piano'?'resonance':'ring';
    const inner=simplify(`<g transform="translate(0 ${-(LIFT[id]||0)})">${D[id]()}</g>`+base(extra));
    const ks=[...inner.matchAll(/data-k="(\S+)/g)].map(x=>x[1]).sort().join(' '),want=['room','touch','volund.output',extra].sort().join(' ');if(ks!=want)throw Error(`${id}：つまみが違う ${ks}`);
    if(/NaN|undefined/.test(inner))throw Error(`${id}：数でない所がある`);
    fs.writeFileSync(path.join(out,id+'.svg'),`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 720 400">\n${inner}\n</svg>\n`)}
  console.log(Object.keys(D).length+' 種類の図を書きました')}
