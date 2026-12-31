// voice.js の後ろにつなげて、裏のスレッドで動かす
let v,start=0,done=0,on=false;const L=new Float32Array(1024),R=new Float32Array(1024);
onmessage=e=>{const m=e.data;if(m[0]=='begin'){v=new Voice(m[1],m[2],m=>postMessage(m));postMessage(['begun'])}else if(m[0]=='rest')on=false;else{v.told(m);if(!on){on=true;start=performance.now();done=0}}};
setInterval(()=>{if(!on||!v)return;const want=(performance.now()-start)/1e3*v.rate;if(want-done>v.rate*.3){start=performance.now();done=0;return}while(done<want){v.run(1024,L,R);done+=1024}},8);
