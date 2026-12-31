// ページの背景の砂。文字、弦、管の空気、膜、板へと形を変え、鳴っている音の大きさで跳ねる
const Sand=(()=>{
try{
const cv=document.getElementById('sand'),gl=cv.getContext('webgl',{alpha:true,antialias:false,premultipliedAlpha:true});if(!gl)return null;
const small=Math.min(innerWidth,innerHeight)<600,N=small?34000:80000,rnd=Math.random;
const VS=`precision highp float;attribute vec3 a,b;attribute vec4 r;uniform vec2 size,ca,cb,tap;uniform float sa,sb,ka,kb,mixed,time,level,dot_,tapped;varying float shade;
const float PI=3.14159265;
vec3 tilt(vec3 p,float t){float c=cos(t),s=sin(t);return vec3(p.x,p.y*c-p.z*s,p.y*s+p.z*c);}
vec3 live(vec3 p,float k,out float ink){ink=1.;float hop=abs(sin(time*(7.+9.*r.y)+r.z*40.))*r.w*r.w;
 if(k<.5){p.y+=hop*level*.16;p.xz+=(r.yz-.5)*level*.05;ink=.92;}
 else if(k<1.5){float u=(p.x+1.)*.5,own=step(.45,r.x)*r.w*6.283,amp=.05+.62*level;
  p.y+=amp*(sin(PI*u)*sin(time*5.+own)+.42*sin(2.*PI*u)*sin(time*10.+own*2.)+.2*sin(3.*PI*u)*sin(time*15.+own*3.))*.62;ink=r.x<.45?1.:.42;}
 else if(k<2.5){float u=(p.x+1.)*.5;p.x+=(.05+.2*level)*(cos(PI*u*2.)*sin(time*4.)+.5*cos(PI*u*4.)*sin(time*8.));p.y+=(r.y-.5)*.04*level;ink=.85;}
 else if(k<3.5){float q=length(p.xy),w=atan(p.y,p.x);p.z+=(.05+.5*level)*(sin(PI*q)*cos(2.*w)*sin(time*5.)+.5*cos(PI*.5*q)*sin(time*3.1));p.z+=hop*level*.22;p=tilt(p,-1.02);ink=.8;}
 else if(k<4.5){p.z+=hop*level*.6;p.xy+=(r.yz-.5)*level*.05;p=tilt(p,-.86);ink=.95;}
 else{ink=0.;}
 return p;}
void main(){float m=clamp(mixed*1.7-r.x*.7,0.,1.);m=m*m*(3.-2.*m);float ia,ib;vec3 p=live(a,ka,ia),q=live(b,kb,ib);
 // 消える先は、画面の下。砂なので落ちる
 vec2 A=ka>4.5?vec2(ca.x+a.x*size.x*.55,size.y*1.06+r.y*60.):ca+vec2(p.x,-p.y)*sa/(1.+.28*-p.z),B=kb>4.5?vec2(cb.x+b.x*size.x*.55,size.y*1.06+r.y*60.):cb+vec2(q.x,-q.y)*sb/(1.+.28*-q.z);
 float fly=m*(1.-m)*4.;vec2 P=mix(A,B,m);P+=(r.yz-.5)*fly*min(size.x,size.y)*.34;if(kb>4.5)P.y=mix(A.y,B.y,m*m);
 vec2 d=P-tap;float far=length(d)/(min(size.x,size.y)*.42),wave=exp(-tapped*3.4)*exp(-pow((far-tapped*1.8)*3.2,2.));P+=normalize(d+.001)*wave*70.*(.3+r.w);
 shade=mix(ka>4.5?ib:ia,kb>4.5?ia:ib,m)*(.5+.5*r.y);gl_Position=vec4(P.x/size.x*2.-1.,1.-P.y/size.y*2.,0.,1.);gl_PointSize=dot_*(.75+.6*r.z);}`;
const FS=`precision mediump float;varying float shade;void main(){vec2 d=gl_PointCoord-.5;float a=smoothstep(.5,.3,length(d))*shade;gl_FragColor=vec4(vec3(.06)*a,a);}`;
const sh=(t,s)=>{const o=gl.createShader(t);gl.shaderSource(o,s);gl.compileShader(o);if(!gl.getShaderParameter(o,gl.COMPILE_STATUS))throw Error(gl.getShaderInfoLog(o));return o},pr=gl.createProgram();
gl.attachShader(pr,sh(gl.VERTEX_SHADER,VS));gl.attachShader(pr,sh(gl.FRAGMENT_SHADER,FS));gl.linkProgram(pr);gl.useProgram(pr);const U=n=>gl.getUniformLocation(pr,n),u={};for(const n of['size','ca','cb','tap','sa','sb','ka','kb','mixed','time','level','dot_','tapped'])u[n]=U(n);
gl.enable(gl.BLEND);gl.blendFunc(gl.ONE,gl.ONE_MINUS_SRC_ALPHA);
const bind=(buf,n,c)=>{const l=gl.getAttribLocation(pr,n);gl.bindBuffer(gl.ARRAY_BUFFER,buf);gl.enableVertexAttribArray(l);gl.vertexAttribPointer(l,c,gl.FLOAT,false,0,0)},store=d=>{const b=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,b);gl.bufferData(gl.ARRAY_BUFFER,d,gl.STATIC_DRAW);return b};
bind(store(Float32Array.from({length:N*4},rnd)),'r',4);
const fill=f=>{const o=new Float32Array(N*3);for(let i=0;i<N;i++){const p=f(i);o[i*3]=p[0];o[i*3+1]=p[1];o[i*3+2]=p[2]||0}return store(o)};
// 文字の形に砂を置く。横が -1 から 1
function word(lines,weight){const c=document.createElement('canvas'),W=c.width=1400,x=c.getContext('2d',{willReadFrequently:true});const font=s=>`${weight} ${s}px Geist,"Helvetica Neue",Arial,sans-serif`;x.font=font(100);const s=100*W*.985/Math.max(...lines.map(l=>x.measureText(l).width)),gap=s*.84,H=c.height=Math.ceil(gap*lines.length+s*.1);x.font=font(s);x.textAlign='center';lines.forEach((l,i)=>x.fillText(l,W/2,gap*(i+.9)));
 const d=x.getImageData(0,0,W,H).data,at=[];for(let i=3;i<d.length;i+=4)if(d[i]>120)at.push((i-3)/4);return fill(()=>{const k=at[rnd()*at.length|0];return[(k%W+rnd())/W*2-1,(H/2-(k/W|0)-rnd())/W*2,(rnd()-.5)*.04]})}
const far=()=>{const a=rnd()*6.283,q=(rnd()+rnd()+rnd()-1.5)*.03;return[Math.cos(a)*q,Math.sin(a)*q]};
// 板の砂は、揺れない線へ集まる
function plate(n,m){const P=Math.PI,f=(x,y)=>Math.cos(n*P*x)*Math.cos(m*P*y)-Math.cos(m*P*x)*Math.cos(n*P*y);return fill(()=>{let x=rnd()*2-1,y=rnd()*2-1;if(rnd()>.04)for(let i=0;i<14;i++){const e=.001,v=f(x,y),gx=(f(x+e,y)-v)/e,gy=(f(x,y+e)-v)/e,g=gx*gx+gy*gy+4;x-=v*gx/g*.7;y-=v*gy/g*.7}x+=(rnd()-.5)*.022;y+=(rnd()-.5)*.022;return[Math.max(-1,Math.min(1,x)),Math.max(-1,Math.min(1,y)),0]})}
const make={name:()=>word(innerWidth/innerHeight<.8?['HLJ','OMR']:['HLJOMR'],600),size:()=>word(['{kb} KB'],600),string:()=>fill(()=>{const[y,z]=far();return[rnd()*2-1,y,z]}),air:()=>fill(()=>{const a=rnd()*6.283,q=rnd()<.6?.2:.2*Math.sqrt(rnd());return[rnd()*2-1,q*Math.sin(a),q*Math.cos(a)]}),skin:()=>fill(()=>{const q=Math.sqrt(rnd()),a=rnd()*6.283;return[q*Math.cos(a),q*Math.sin(a),0]}),plate:()=>plate(3,5),off:()=>fill(()=>[rnd()*2-1,0,0])},kinds={name:0,size:0,string:1,air:2,skin:3,plate:4,off:5};
let kept={},W=0,H=0,D=1;const buf=k=>kept[k]??=make[k]();
function place(k){const tall=W/H<.8;if(k=='name')return tall?[W*.5,H*.31,W*.43]:[W*.5,H*.36,Math.min(W*.46,H*1.05)];if(k=='size')return[W*.5,tall?H*.34:H*.38,Math.min(W*.45,H*.95)];if(tall)return[W*.5,H*.31,W*(k=='plate'?.36:k=='skin'?.43:.45)];return[W*.715,H*.52,Math.min(W*.24,H*.42)*(k=='plate'?.86:1)]}
let A='off',B='name',mixed=0,time=0,level=0,want=0,tap=[-9e3,-9e3],tapped=9,resting=false;
function size(){const w=innerWidth,h=cv.clientHeight;if(w==W&&Math.abs(h-H)<2)return;const turned=(W/H<.8)!=(w/h<.8);W=w;H=h;D=Math.min(2,devicePixelRatio||1);cv.width=W*D;cv.height=H*D;gl.viewport(0,0,cv.width,cv.height);if(turned)delete kept.name}
document.fonts?.load('600 40px Geist').then(()=>{delete kept.name;delete kept.size},()=>{});
return{go(k){if(k==B)return;if(mixed>.5)A=B;B=k;mixed=0},hear(v){want=Math.max(want,Math.min(1,v))},tap(x,y){tap=[x,y];tapped=0},get now(){return B},
 frame(dt,calm){size();mixed=calm?1:Math.min(1,mixed+dt/1.25);if(!calm)time+=dt;level+=(want-level)*(want>level?.5:.09);want*=Math.exp(-dt*7);tapped+=dt;
  if(B=='off'&&mixed>=1){if(!resting){gl.clear(gl.COLOR_BUFFER_BIT);resting=true}return}resting=false;
  bind(buf(A),'a',3);bind(buf(B),'b',3);const p=place(A=='off'?B:A),q=place(B=='off'?A:B);gl.uniform2f(u.size,W,H);gl.uniform2f(u.ca,p[0],p[1]);gl.uniform2f(u.cb,q[0],q[1]);gl.uniform1f(u.sa,p[2]);gl.uniform1f(u.sb,q[2]);gl.uniform1f(u.ka,kinds[A]);gl.uniform1f(u.kb,kinds[B]);
  gl.uniform1f(u.mixed,mixed);gl.uniform1f(u.time,time);gl.uniform1f(u.level,calm?0:level);gl.uniform1f(u.dot_,(W<600?1.7:1.9)*D);gl.uniform2f(u.tap,tap[0],tap[1]);gl.uniform1f(u.tapped,tapped);gl.clear(gl.COLOR_BUFFER_BIT);gl.drawArrays(gl.POINTS,0,N)}}
}catch(e){console.warn('砂を描けないため、砂なしで続ける',e);return null}})();
