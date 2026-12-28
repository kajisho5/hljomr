// node measure.cjs <trial room dist> with node-web-audio-api 1.0.8.
// Same three synthesized channels per pitch. No audio files written.
const { OfflineAudioContext } = require("node-web-audio-api");
const fs = require("node:fs"),
  vm = require("node:vm"),
  assert = require("node:assert/strict");
const read = (name) => fs.readFileSync(process.argv[2] + "/" + name);
assert.deepEqual(read("people.js"), fs.readFileSync(__dirname + "/people.js"));
const { Room, PianoPeople } = vm.runInNewContext(
  ["microphones", "field", "capture", "human", "people", "room"]
    .map((name) => read(name + ".js"))
    .join("\n;") + "\n({Room,PianoPeople})",
  { Float32Array, atob, WebAssembly },
);
const rate = 48000,
  wasm = new WebAssembly.Module(read("horizon.wasm"));
function strike(key) {
  const m = new WebAssembly.Instance(wasm).exports;
  const ptr = m.init(rate, 2, 1);
  const buf = new Float32Array(m.memory.buffer, ptr, 384);
  assert(
    m.registers(7) &&
      m.study(511) &&
      m.horizon(-1, 262143, 36, true) &&
      m.resonance(1048575) &&
      m.treble(15) &&
      m.grand(1048575) &&
      m.concert(2097151) &&
      m.radiation(255) &&
      m.action(0, 0.15, 0.25),
  );
  const dry = Array.from({ length: 3 }, () => new Float32Array(rate));
  m.event(1, key, 115);
  for (let t = 0; t < rate; t += 128) {
    m.render(0, 128);
    for (let i = 0; i < 128; i++)
      for (let c = 0; c < 3; c++) dry[c][t + i] = 4 * buf[3 * i + c];
  }
  return dry;
}
function room(human, mics, enabled = true) {
  return {
    ...Room.state,
    enabled,
    mics,
    capture: {
      human,
      performer: 0,
      temp: 20,
      rh: 50,
      depth: 20,
      height: 6,
      walls: "timber",
      floor: "timber",
      ceiling: "timber",
      drive: 0,
      field: 1023,
      detail: true,
      audience: 0.35,
    },
  };
}
async function take(dry, s) {
  const q = Room.parameters(s);
  for (const ch of q.channels) {
    assert.equal(ch.rays.length, 11 + 3 * s.capture.human.people.length);
    assert(ch.rays.every((r) => Number.isFinite(r.delay + r.level + r.hz)));
    if (s.capture.human.solo)
      assert(ch.rays.slice(0, 11).every((r) => r.level === 0));
  }
  const ac = new OfflineAudioContext(2, rate, rate),
    src = ac.createBufferSource();
  const b = ac.createBuffer(3, rate, rate);
  dry.forEach((x, i) => b.copyToChannel(x, i));
  src.buffer = b;
  const stage = Room.create(ac, src, true, s);
  src.start();
  const out = await ac.startRendering();
  stage.dispose();
  // Own both channels before the native host releases the AudioBuffer.
  return {
    q,
    pcm: [0, 1].map((i) => Float32Array.from(out.getChannelData(i))),
  };
}
function compare(num, key, id, setup, a, b) {
  let ref = 0,
    diff = 0,
    test = 0,
    peak = 0;
  for (let c = 0; c < 2; c++)
    for (let i = 0; i < rate; i++) {
      const x = a.pcm[c][i],
        y = b.pcm[c][i];
      ref += x * x;
      test += y * y;
      diff += (x - y) ** 2;
      peak = Math.max(peak, Math.abs(y));
    }
  assert(ref > 0 && test > 0 && diff > 0 && Number.isFinite(diff));
  const db = (v) => (10 * Math.log10(v / ref)).toFixed(4);
  console.log(
    [
      num,
      key,
      id,
      setup,
      b.q.channels.length,
      b.q.channels[0].rays.length,
      a.q.decay.toFixed(7),
      b.q.decay.toFixed(7),
      db(diff),
      db(test),
      peak.toFixed(6),
    ].join(","),
  );
}
function bench() {
  console.log("condition,mics,rays_per_mic,median_us");
  const cases = [];
  for (const id of ["empty", "seated", "duet"])
    for (const n of [1, 2, 4]) {
      const s = room(
        PianoPeople.pair(id)[1],
        Array.from({ length: n }, (_, i) => Room.createMic(i)),
      );
      cases.push({ id, n, s, times: [] });
    }
  // Rotate the starting case, so initial JIT work does not penalize one setup.
  for (let j = 0; j < 12; j++) {
    for (let i = 0; i < cases.length; i++) {
      const { s, times } = cases[(i + j) % cases.length];
      const start = performance.now();
      for (let k = 0; k < 300; k++) Room.parameters(s);
      if (j > 2) times.push(((performance.now() - start) * 1000) / 300);
    }
  }
  for (const { id, n, s, times } of cases) {
    console.log(
      [
        id,
        n,
        Room.parameters(s).channels[0].rays.length,
        times.sort((a, b) => a - b)[4].toFixed(2),
      ].join(","),
    );
  }
}
async function run() {
  const keys = [36, 60, 96],
    sources = keys.map(strike);
  console.log(
    "exp,key,condition,capture,mics,rays_per_mic,decay_A_s,decay_B_s,residual_db,level_change_db,peak_B",
  );
  let num = 311;
  const pair = async (i, id, setup, mics) => {
    const [a, b] = PianoPeople.pair(id);
    const ref = await take(sources[i], room(a, mics)),
      out = await take(sources[i], room(b, mics));
    assert.equal(out.q.decay, Room.parameters(room(b, Room.initial())).decay);
    compare(num++, keys[i], id, setup, ref, out);
  };
  for (const id of [
    "seated",
    "standing",
    "duet",
    "front",
    "tall",
    "broadBody",
    "heavy",
    "lean",
  ])
    for (let i = 0; i < 3; i++) await pair(i, id, "pair", Room.initial());
  await pair(1, "duet", "single", [Room.createMic(0)]);
  await pair(
    1,
    "duet",
    "four",
    [0, 1, 2, 3].map((i) => Room.createMic(i)),
  );
  await pair(1, "duet", "under", [Room.createMic(2)]);
  await pair(
    1,
    "duet",
    "figure8",
    Room.initial().map((m) => ({ ...m, model: "figure8", voicing: "ribbon" })),
  );
  await pair(1, "clothOnly", "solo", Room.initial());
  await pair(1, "sizeOnly", "solo", Room.initial());
  const [a, b] = PianoPeople.pair("duet");
  const bypass = (h) => take(sources[1], room(h, Room.initial(), false));
  assert.deepEqual((await bypass(a)).pcm, (await bypass(b)).pcm);
}
if (process.argv.includes("--bench")) bench();
else
  run().catch((e) => {
    console.error(e);
    process.exitCode = 1;
  });
