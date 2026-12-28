"use strict";
const test = require("node:test"),
  assert = require("node:assert/strict");
const P = require("./placements"),
  M = require("./microphones"),
  Monitor = require("./monitor");
test("templates are distinct and positions are valid for shared capsules", () => {
  const rows = P.list();
  assert.equal(rows.length, 54);
  assert.equal(new Set(rows.map((r) => r.id)).size, 54);
  assert.equal(new Set(rows.map((r) => r.instrument)).size, 25);
  for (const row of rows) {
    assert(row.channels.length >= 1 && row.channels.length <= 4);
    for (const mic of row.channels) {
      assert(M.profiles[mic.model] && M.voicings[mic.voicing]);
      assert(Math.abs(mic.pan) <= 1 && Number.isFinite(mic.x + mic.h + mic.z));
      const dir = M.axis(mic);
      assert(Math.abs(Math.hypot(dir.x, dir.z, dir.h) - 1) < 1e-9);
      const p = M.capsule(mic).pickup({ x: 0, z: 0, h: 0 });
      assert(Number.isFinite(p.amplitude + p.delay));
    }
  }
  const copy = P.get("piano-four");
  copy.channels[0].h = 0;
  assert.notEqual(P.get("piano-split").channels[0].h, 0);
  assert.throws(() => P.get("__proto__"));
});
test("stereo baselines and included angles in three dimensions", () => {
  for (const [key, d, angle] of [
    ["piano-xy", 0, 90],
    ["piano-ab", 0.3, 0],
    ["piano-ortf", 0.17, 110],
    ["orchestra-ortf", 0.17, 110],
  ]) {
    const [l, r] = P.get(key).channels;
    assert(Math.abs(Math.hypot(l.x - r.x, l.z - r.z, l.h - r.h) - d) < 1e-8);
    const a = M.axis(l),
      b = M.axis(r);
    assert(
      Math.abs(
        a.x * b.x + a.z * b.z + a.h * b.h - Math.cos((angle * Math.PI) / 180),
      ) < 1e-8,
    );
  }
});
test("contralateral delay follows angle, temperature and head radius", () => {
  const p = Monitor.geometry(20, 50);
  assert(p.delay > 0.00025 && p.delay < 0.00027);
  assert(p.cutoff > 600 && p.cutoff < 650 && p.level < 1);
  assert.equal(Monitor.geometry(20, 50, 0.0875, 0).delay, 0);
  assert(Monitor.geometry(30, 50).delay < p.delay);
  assert(Monitor.geometry(20, 50, 0.1).delay > p.delay);
  assert.throws(() => Monitor.geometry(20, 50, -1));
});
test("portable catalog agrees with the live placements and has source links", () => {
  const { placements, references } = require("./placements.json");
  assert.deepEqual(placements, P.list());
  for (const row of placements)
    for (const ref of row.source)
      assert(references[ref]?.startsWith("https://"));
});
