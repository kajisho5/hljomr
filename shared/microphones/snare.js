"use strict";
// Minimal routing example for a mono snare source. These are illustrative
// positions in metres, not a measured model of a drum or a particular mic.
function snarePair(Mics, topModel = "cardioid", bottomModel = "cardioid") {
  const placements = [
    { h: 0.12, pitch: 270, model: topModel, pan: -0.25 },
    { h: -0.16, pitch: 90, model: bottomModel, pan: 0.25 },
  ];
  return placements.map((m) => {
    const mic = Mics.capsule({ ...m, x: 0, z: 0 });
    const point = mic.pickup({ x: 0, h: 0, z: 0 });
    return {
      delay: point.delay,
      direct: 0.16 * point.amplitude,
      pan: m.pan,
      bass: mic.bass + point.bass,
      brightness: mic.high + point.high,
    };
  });
}
if (typeof module !== "undefined" && module.exports) module.exports = snarePair;
