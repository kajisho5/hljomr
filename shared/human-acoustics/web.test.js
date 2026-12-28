"use strict";
const test = require("node:test");
const assert = require("node:assert/strict");
const Mic = require("../microphones/microphones.js");
const trace = require("./human.js").create(
  require("node:fs").readFileSync(
    __dirname + "/target/wasm32-unknown-unknown/release/human_acoustics.wasm",
  ),
);
const a = { x: 0, z: -2, h: 0.8 },
  b = { x: 0, z: 2, h: 0.8 };
const person = { floor: { x: 0, z: 0, h: 0 } };
test("vacant stage and two occupied paths across the same segment", () => {
  const empty = trace([], a, b);
  assert.deepEqual(empty, {
    transmission: [1, 1, 1],
    absorption: [0, 0, 0],
    scatter: [],
    shadows: [],
  });
  const one = trace([person], a, b, [[a, b, a]]);
  const two = trace([person, { floor: { x: 0, z: 1, h: 0 } }], a, b);
  assert.equal(two.scatter.length, 6);
  assert(two.transmission[2] < one.transmission[2]);
  assert.deepEqual(
    one.shadows[0],
    one.transmission.map((t) => t * t),
  );
  assert.deepEqual(
    two.absorption,
    one.absorption.map((t) => 2 * t),
  );
});
test("cello to rear lobe retains polarity and does not alias the next query", () => {
  const cello = { x: 0, z: -0.6, h: 0.85 },
    mic = Mic.capsule({ ...b, model: "figure8" });
  const first = trace([person], cello, b);
  const previous = JSON.stringify(first);
  trace([{ ...person, pose: "standing", clothing: "light" }], cello, b);
  assert.equal(JSON.stringify(first), previous);
  for (const ray of first.scatter) {
    assert(mic.pickup(ray.centre).response * ray.gain[1] < 0);
    assert(ray.metres > 2.6 && ray.hz > 0);
  }
});
test("invalid scenes fail without returning stale data", () => {
  for (const p of [
    { pose: "unknown" },
    { height: NaN },
    { clothing: "?" },
    { floor: {} },
  ])
    assert.throws(() => trace([{ ...person, ...p }], a, b), RangeError);
  assert.throws(() => trace([person], a, b, [[a]]), RangeError);
  assert.throws(() => trace([person], a, { ...b, z: NaN }), RangeError);
  assert.equal(trace([person], a, b).scatter.length, 3);
});
