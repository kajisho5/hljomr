"use strict";
const { test } = require("node:test");
const assert = require("node:assert/strict");
const M = require("./microphones.js");
const snarePair = require("./snare.js");
const origin = { x: 0, h: 0, z: 0 };
const near = (a, b) => assert(Math.abs(a - b) < 1e-12, `${a} vs ${b}`);

test("full rotations and signed three-dimensional distance", () => {
  for (const yaw of [0, 45, 90, 200, 360])
    for (const pitch of [0, 90, 135, 270, 360]) {
      const v = M.axis({ yaw, pitch });
      near(Math.hypot(v.x, v.z, v.h), 1);
      const mic = M.capsule({ ...origin, yaw: yaw + 360, pitch: pitch + 360 });
      const p = mic.pickup(v);
      near(p.distance, 1);
      near(p.response, 1);
      near(p.delay, 1 / 343);
    }
});
test("front, rear, null and polarity", () => {
  for (const [model, rear, side] of [
    ["cardioid", 0, 0.5],
    ["omni", 1, 1],
    ["figure8", -1, 0],
  ]) {
    const { pickup } = M.capsule({ ...origin, model });
    near(pickup({ ...origin, z: 1 }).response, 1);
    near(pickup({ ...origin, z: -1 }).response, rear);
    near(pickup({ ...origin, x: 1 }).response, side);
    assert(Number.isFinite(pickup(origin).amplitude));
  }
  assert.throws(() => M.capsule({ ...origin, model: "unknown" }), TypeError);
});
test("instrument-specific radiation points and custom profile", () => {
  const m = M.capsule(
    { ...origin, roll: 180 },
    { response: (c, m) => (c * m.roll) / 360, high: -2 },
  );
  near(m.pickup({ ...origin, z: 0.5 }).response, 0.5);
  near(m.pickup({ ...origin, z: -1 }).response, -0.5);
  near(m.high, -2);
});
test("two microphones on opposing sides of a snare", () => {
  const [a, b] = snarePair(M);
  near(a.delay, 0.12 / 343);
  near(b.delay, 0.16 / 343);
  near(a.direct, 0.16 / 0.36);
  near(b.direct, 0.16 / 0.4);
});
test("channel growth, mute and reuse without disconnecting another send", () => {
  let gains = 0;
  const param = () => ({
    value: 0,
    setTargetAtTime(x) {
      this.value = x;
    },
  });
  const node = () => ({
    edges: new Set(),
    connect(n) {
      this.edges.add(n);
    },
    disconnect(n) {
      if (n) this.edges.delete(n);
      else this.edges.clear();
    },
    gain: param(),
    pan: param(),
    frequency: param(),
    delayTime: param(),
  });
  const ac = {
    createBiquadFilter: node,
    createGain() {
      gains++;
      return node();
    },
    createDelay: node,
    createStereoPanner: node,
    currentTime: 0,
  };
  const src = node(),
    other = node();
  src.connect(other);
  const rack = M.createRack(ac, src, node());
  const pair = snarePair(M);
  rack.apply(pair);
  assert.equal(gains, 2);
  const paths = [...src.edges].slice(1);
  const gainOf = (path) => {
    for (let i = 0; i < 3; i++) path = [...path.edges][0];
    return path.gain.value;
  };
  rack.apply([pair[0]]);
  near(gainOf(paths[1]), 0);
  rack.apply(pair, false);
  near(gainOf(paths[0]), 0);
  rack.apply(pair);
  assert.equal(gains, 2);
  near(gainOf(paths[1]), pair[1].direct);
  rack.apply([...pair, ...pair, ...pair]);
  assert.equal(gains, 6);
  rack.dispose();
  assert.deepEqual([...src.edges], [other]);
});
test("directional capsules retain rear polarity and limit proximity gain", () => {
  for (const [model, rear, loss] of [["wide", 0.5, 3], ["narrow", -0.3, 6]]) {
    const { pickup } = M.capsule({ ...origin, model });
    const front = pickup({ ...origin, z: 0.1 });
    const back = pickup({ ...origin, z: -0.1 });
    const side = pickup({ ...origin, x: 0.1 });
    near(front.response, 1);
    near(front.high, 0);
    near(back.response, rear);
    near(back.high, -loss);
    near(side.high, -loss/2);
    near(side.bass, 0);
    assert(front.bass > pickup({ ...origin, z: 1 }).bass);
    assert(pickup(origin).bass <= 6);
    for (const pitch of [90, 270]) {
      const p = M.capsule({ ...origin, model, pitch }).pickup({ ...origin, h: pitch === 90 ? 0.1 : -0.1 });
      near(p.bass, front.bass);
      near(p.high, 0);
    }
  }
  const zero = M.capsule({...origin, model:"narrow"}).pickup({ ...origin, z:-7, x: Math.sqrt(120) });
  near(zero.response, 0);
});
test("original polar patterns add no distance or angle dependent EQ", () => {
  for (const model of ["cardioid","omni","figure8"]) {
    const p = M.capsule({ ...origin, model }).pickup({ ...origin, z: -0.01 });
    near(p.bass, 0);
    near(p.high, 0);
  }
});
