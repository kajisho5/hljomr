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
  // Proposed pressure reflection coefficients, bass/mid/treble.
  const bands = { timber:[0.86,0.78,0.63], stone:[0.95,0.91,0.87], textile:[0.79,0.43,0.2] };
  function axial(room) {
    const c=air(room.temp,room.rh).speed;
    return [room.width,room.depth,room.height].map(length=>c/(2*length));
  }
  // Velocity pickups have a differentiating zero below the load corner.
  // AC coupling also returns the saturated output to its resting bias.
  function circuit(kind,drive) {
    const [ohms,corner,body,db] = ({
      condenser:[50,8,11800,1.1], dynamic:[280,64,5600,1.7],
      ribbon:[190,42,3800,-1.2], flat:[0,0,1000,0]
    })[kind];
    return {voltage:2000/(2000+ohms),corner,body,db,recovery:drive?6+drive*12:0};
  }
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
      result.push({...(room.detail?{bands:bands[material]}:{}),delay:p.distance/gas.speed,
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
  function rack(ac,points,mono,bus,api,detail=false){
    const channels=[];
    function channel(rayCount){
      const tone=api.toneStage(ac);
      function path(source){
        const delay=ac.createDelay(0.4),filter=ac.createBiquadFilter(), gain=ac.createGain();
        gain.gain.value=0;
        filter.type="lowpass";filter.Q.value=-3;
        source.connect(delay);delay.connect(filter);filter.connect(gain);gain.connect(tone.input);
        if(!detail)return {source,delay,filter,gain};
        const low=ac.createBiquadFilter(),high=ac.createBiquadFilter();
        low.type="lowshelf";low.frequency.value=400;
        high.type="highshelf";high.frequency.value=3700;
        filter.disconnect();filter.connect(low);low.connect(high);high.connect(gain);
        return {source,delay,filter,gain,low,high};
      }
      const rays=points.map(path);
      function grow(count){
        while(rays.length<count)rays.push(path(mono));
      }
      grow(rayCount);
      const membrane=ac.createBiquadFilter(), preamp=ac.createWaveShaper(), pan=ac.createStereoPanner();
      tone.output.connect(membrane);membrane.connect(preamp);preamp.connect(pan);pan.connect(bus);
      if(!detail)return {rays,grow,tone,membrane,preamp,pan};
      const body=ac.createBiquadFilter(),coil=ac.createBiquadFilter(),load=ac.createGain(),bias=ac.createBiquadFilter();
      body.type="peaking";body.Q.value=0.9;
      membrane.disconnect();membrane.connect(body);body.connect(coil);coil.connect(load);load.connect(preamp);
      preamp.disconnect();preamp.connect(bias);bias.connect(pan);
      return {rays,grow,tone,membrane,preamp,pan,body,coil,load,bias};
    }
    function apply(settings,enabled){
      const previous=channels.length;
      while(channels.length<settings.length)channels.push(channel(settings[channels.length].rays.length));
      channels.forEach((c,i)=>{
        const set=(param,v)=>{if(i>=previous)param.value=v;else param.setTargetAtTime(v,ac.currentTime,0.025);};
        const m=settings[i], oldLength=c.rays.length;
        if(m)c.grow(m.rays.length);
        c.rays.forEach(({delay,filter,gain,low,high},j)=>{
          const ray=m?.rays[j];
          if(ray){
            // Start new taps at the correct distance. Only ramp their level.
            const tune=j<oldLength?set:(param,value)=>{param.value=value;};
            if(detail){
              const [a,b,c]=ray.bands||[1,1,1];
              tune(low.gain,20*Math.log10(a/b));
              tune(high.gain,20*Math.log10(c/b)+(ray.tilt||0));
            }
            tune(delay.delayTime,ray.delay);
            tune(filter.frequency,Math.min(ray.hz,ac.sampleRate*0.48));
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
        if(detail){
          const e=circuit(m.voicing,m.drive);
          set(c.body.frequency,e.body);set(c.body.gain,e.db);
          set(c.load.gain,e.voltage);
          for(const [stage,hz] of [[c.coil,e.corner],[c.bias,e.recovery]]){
            stage.type=hz?"highpass":"peaking";
            set(stage.frequency,hz||1000);stage.Q.value=hz?-3:1;set(stage.gain,0);
          }
        }
        if(c.drive!==m.drive){
          if(m.drive||c.drive)c.preamp.curve=m.drive?saturation(m.drive):null;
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
  return {air,paths,saturation,capsules,surfaces,rack,axial,circuit,bands};
})();
if(typeof module!=="undefined"&&module.exports)module.exports=Capture;
