"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const Capture = require("./capture.js");
const Microphones = require("./microphones.js");

const room = {
  width: 16,
  depth: 22,
  height: 8,
  lid: 1,
  walls: "stone",
  floor: "timber",
  ceiling: "textile",
  temp: 20,
  rh: 50,
};
const point = { x: 0, z: 0, h: 0.2, model: "omni" };
function rays(changes = {}, receiver = point) {
  const mic = Microphones.capsule(receiver);
  return Capture.paths({ ...room, ...changes }, receiver, mic.pickup);
}
test("six image sources and two lid paths have distinct travel times", () => {
  const r = rays(),
    c = Capture.air(20, 50).speed;
  assert.equal(r.length, 8);
  assert.equal(r[0].delay, r[2].delay);
  assert.equal(r[0].delay, Math.hypot(16, 0.2) / c);
  assert.equal(r[1].delay, Math.hypot(22, 0.2) / c);
  assert.equal(r[4].delay, 2.2 / c);
  assert.equal(r[5].delay, 13.8 / c);
  assert.equal(r[7].level, 0);
  const closed = rays({ lid: 0 });
  assert(closed[7].level > 0);
  assert(closed[6].delay < r[6].delay);
  assert.deepEqual(closed.slice(0, 6), r.slice(0, 6));
});
test("materials alter only their own reflections", () => {
  const r = rays();
  const soft = rays({ walls: "textile" });
  assert(soft[0].hz < r[0].hz && soft[0].level < r[0].level);
  assert.equal(soft[0].delay, r[0].delay);
  assert.deepEqual(soft.slice(4), r.slice(4));
});
test("warming changes time of flight, humidity affects loss, polar sign survives", () => {
  const r = rays();
  assert(rays({ temp: 30 })[0].delay < r[0].delay);
  assert(rays({ rh: 70 })[0].hz > r[0].hz);
  assert.throws(() => Capture.air(NaN, 70));
  const d = rays({}, { ...point, model: "figure8", yaw: 90, pitch: 0 });
  assert(d[0].level * d[2].level < 0);
});
test("preamplifier stays monotonic and symmetric with no DC offset", () => {
  for (const amount of [0, 0.35, 1]) {
    const curve = Capture.saturation(amount);
    assert.equal(curve[1024], 0);
    for (let i = 1; i < curve.length; i++) {
      assert(curve[i] > curve[i - 1]);
      assert(curve[i] === -curve[2048 - i]);
    }
    if (amount) assert(curve.at(-1) < 1);
  }
});
test("detail keeps old paths intact, scales axial modes and separates loads",()=>{
  const old=rays(), current=rays({detail:true});
  assert(!old[0].bands);
  assert.deepEqual(current[0].bands,Capture.bands.stone);
  assert.deepEqual(current[5].bands,Capture.bands.textile);
  assert.equal(Capture.axial(room)[0],2*Capture.axial({...room,width:32})[0]);
  assert(Capture.circuit("dynamic",1).voltage<Capture.circuit("condenser",1).voltage);
  assert.equal(Capture.circuit("flat",0).recovery,0);
  assert(Capture.circuit("ribbon",1).recovery>0);
});
test("bypassing electrical filters leaves finite unity peaking filters",()=>{
  const param=()=>({value:1,setTargetAtTime(v){this.value=v;}});
  const node=()=>({gain:param(),Q:param(),frequency:param(),delayTime:param(),pan:param(),connect(){},disconnect(){}});
  const filters=[];
  const ac={createBiquadFilter(){const f=node();filters.push(f);return f;},
    createDelay:node,createStereoPanner:node,createGain:node,createWaveShaper:node};
  const api={toneStage(){return {input:node(),output:node(),apply(){}};}};
  const rack=Capture.rack(ac,[],node(),node(),api,true);
  for (const [voicing,drive] of [["flat",0],["dynamic",1],["condenser",0],["flat",0]]) {
    rack.apply([{voicing,drive,rays:[],pan:0}],true);
    assert(filters.filter(f=>f.type==="peaking").every(f=>f.Q.value>0));
  }
  rack.dispose();
});

test("extra reflection taps ramp in, mute on removal and reuse their delays", () => {
  const param = () => ({ value: 0, setTargetAtTime(v) { this.value = v; } });
  const node = () => ({
    gain: param(), delayTime: param(), pan: param(), frequency: param(), Q: param(),
    connect() {}, disconnect() {},
  });
  const gains = [], delays = [];
  const ac = {
    sampleRate: 48000, currentTime: 0,
    createDelay() { const n = node(); delays.push(n); return n; },
    createGain() { const n = node(); gains.push(n.gain); return n; },
    createBiquadFilter: node, createWaveShaper: node, createStereoPanner: node,
  };
  const rack = Capture.rack(ac, [node(), node(), node()], node(), node(), Microphones);
  const apply = count => rack.apply([{
    voicing: "flat", pan: 0, drive: 0,
    rays: Array.from({length: count}, (_, i) => ({delay: i / 1000, hz: 4000, level: .25})),
  }], true);
  for (const n of [11, 14, 17, 11, 17]) {
    apply(n);
    assert.equal(gains[n-1]?.value, .25);
    assert.equal(delays[n-1].delayTime.value, (n-1) / 1000);
    assert(gains.slice(n).every(g => g.value === 0));
  }
  assert.equal(delays.length, 17);
  rack.dispose();
});
