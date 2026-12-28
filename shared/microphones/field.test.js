"use strict";
const test = require("node:test"),
  assert = require("node:assert/strict");
const field = require("./field");
const create = () => ({
  pan: -0.92,
  bass: 0,
  rays: Array.from({ length: 11 }, (_, i) => ({
    level: i ? -0.1 : 0.2,
    delay: (i + 1) * 0.002,
    tilt: 0,
  })),
});
const options = {
  points: [0.3, 0.75, 0.5].map((distance) => ({ distance, response: -0.6 })),
  radii: [0.28, 0.13, 0.36],
  height: 0.2,
  lid: 0.6,
  pattern: "figure8",
  audience: 0.5,
  speed: 344,
};
test("bypass and independent pickup corrections", () => {
  assert.deepEqual(field.shape(create(), { ...options, mask: 0 }), create());
  for (let i = 0; i < 9; i++) {
    const c = field.shape(create(), { ...options, mask: 1 << i });
    assert.notDeepEqual(c, create());
    assert(
      c.rays.every(
        (r, j) =>
          r.delay > 0 &&
          Number.isFinite(r.tilt) &&
          Math.sign(r.level) === (j ? -1 : 1),
      ),
    );
  }
});
test("pressure mic has no gradient lift and center stays centered", () => {
  const c = field.shape(
    { ...create(), pan: 0 },
    { ...options, pattern: "omni", mask: 1023 },
  );
  assert.equal(c.bass, 0);
  assert.equal(c.pan, 0);
  const near = field.shape(create(), { ...options, mask: 4 });
  const far = field.shape(create(), {
    ...options,
    mask: 4,
    points: options.points.map((p) => ({ ...p, distance: 4 })),
  });
  assert(near.bass > far.bass && near.bass <= 5);
});
test("Eyring limit for weak absorption", () => {
  assert.equal(field.decay(0, 2, 100, 30), 2);
  assert.equal(field.decay(512, 2, 100, 0), 2);
  assert(Math.abs(field.decay(512, 2, 100, 1e-8) - 2) < 1e-8);
  assert(field.decay(512, 2, 100, 40) < field.decay(512, 2, 100, 20));
});
