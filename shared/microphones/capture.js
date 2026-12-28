"use strict";
// Direct pressure and early reflections meet at each diaphragm before the
// nonlinear preamplifier. All distances are metres, RH in percent.
const Capture = (() => {
  const capsules = {
    flat: null, condenser: [15500, 0.85], dynamic: [8900, 0.74], ribbon: [6400, 0.61],
  };
  const surfaces = {
    timber: [0.78, 5600], stone: [0.91, 10000], textile: [0.43, 2100],
  };
  function air(temp, rh) {
    if (!(temp >= 10 && temp <= 35 && rh >= 25 && rh <= 80))
      throw new RangeError("air");
    return {
      speed: 331.3 + 0.606 * temp + 0.0124 * rh,
      attenuation: 0.012 + 0.045 * (1 - rh / 100) + 0.0004 * (30 - temp),
    };
  }
  // First image in each of six boundaries around a source at the centre.
  // Width, depth and height are independent. The raised lid uses a near
  // reflection plus a low-pass path around the free edge.
  function paths(room, receiver, pickup) {
    const { width, depth, height, walls, floor, ceiling, lid, temp, rh } = room;
    const gas = air(temp,rh);
    const result=[];
    function route(point, material, factor) {
      const p=pickup(point), [r,hz]=surfaces[material];
      result.push({delay:p.distance/gas.speed,
        level:factor*r*p.amplitude, hz:hz*10**(-p.distance*gas.attenuation/20)});
    }
    for(const side of [-1,1]){
      route({x:side*width,z:0,h:0},walls,0.52);
      route({x:0,z:side*depth,h:0},walls,0.52);
    }
    route({x:0,z:0,h:-2},floor,0.42);
    route({x:0,z:0,h:2*(height-1)},ceiling,0.44);
    const slant=lid*0.91;
    const normal=0.06+0.76*Math.sin(slant);
    route({x:-2*normal*Math.sin(slant),z:0,h:2*normal*Math.cos(slant)},
      "timber",receiver.h<0?0.025:0.13);
    const edge={x:0.72,z:0,h:0.06+1.48*Math.sin(slant)};
    const p=pickup(edge),d=p.distance+Math.hypot(edge.x,edge.h);
    result.push({delay:d/gas.speed,level:(1-lid)*0.15*p.response/(0.24+d),
      hz:650+2300*lid});
    return result;
  }
  function saturation(amount){
    const k=8*amount;
    return Float32Array.from({length:2049},(_,i)=>{
      const x=i/1024-1;
      return x/Math.sqrt(1+k*k*x*x);
    });
  }
  function rack(ac,points,mono,bus,api){
    const channels=[];
    function channel(){
      const tone=api.toneStage(ac);
      function path(source){
        const delay=ac.createDelay(0.4),filter=ac.createBiquadFilter(), gain=ac.createGain();
        gain.gain.value=0;
        filter.type="lowpass";filter.Q.value=-3;
        source.connect(delay);delay.connect(filter);filter.connect(gain);gain.connect(tone.input);
        return {source,delay,filter,gain};
      }
      const rays=[...points.map(path),...Array.from({length:8},()=>path(mono))];
      const membrane=ac.createBiquadFilter(), preamp=ac.createWaveShaper(), pan=ac.createStereoPanner();
      tone.output.connect(membrane);membrane.connect(preamp);preamp.connect(pan);pan.connect(bus);
      return {rays,tone,membrane,preamp,pan};
    }
    function apply(settings,enabled){
      const previous=channels.length;
      while(channels.length<settings.length)channels.push(channel());
      channels.forEach((c,i)=>{
        const set=(param,v)=>{if(i>=previous)param.value=v;else param.setTargetAtTime(v,ac.currentTime,0.025);};
        const m=settings[i];
        c.rays.forEach(({delay,filter,gain},j)=>{
          const ray=m?.rays[j];
          if(ray){
            set(delay.delayTime,ray.delay);
            set(filter.frequency,Math.min(ray.hz,ac.sampleRate*0.48));
          }
          set(gain.gain,enabled&&ray?ray.level:0);
        });
        if(!m)return;
        c.tone.apply({...m,voicing:"flat"},set);
        // Normalized mass/spring/dashpot response H(s)=w0²/(s²+w0*s/Q+w0²).
        const spec=capsules[m.voicing];
        c.membrane.type=spec?"lowpass":"peaking";
        set(c.membrane.frequency,spec?.[0]??1000);
        set(c.membrane.Q,spec?20*Math.log10(spec[1]):1);
        if(c.drive!==m.drive){
          c.preamp.curve=m.drive?saturation(m.drive):null;
          c.preamp.oversample=m.drive?"2x":"none";
          c.drive=m.drive;
        }
        set(c.pan.pan,m.pan);
      });
    }
    function dispose(){
      for(const c of channels){
        for(const r of c.rays)r.source.disconnect(r.delay);
        c.pan.disconnect();
      }
      channels.length=0;
    }
    return {apply,dispose};
  }
  return {air,paths,saturation,capsules,surfaces,rack};
})();
if(typeof module!=="undefined"&&module.exports)module.exports=Capture;
