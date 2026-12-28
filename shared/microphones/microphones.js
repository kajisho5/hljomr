"use strict";
// Positions in metres, angles in degrees. No instrument or DOM dependencies.
const Microphones = (() => {
  const profiles = {
    cardioid: {
      name: "単一指向性",
      response: (cos) => (1 + cos) * 0.5,
      bass: 0,
      high: 0,
    },
    omni: { name: "無指向性", response: () => 1, bass: 0, high: 0 },
    figure8: { name: "双指向性", response: (cos) => cos, bass: 0, high: 0 },
  };
  const radians = (d) => (d * Math.PI) / 180;
  function axis({ yaw = 0, pitch = 0 }) {
    const a = radians(yaw),
      e = radians(pitch);
    return {
      x: Math.sin(a) * Math.cos(e),
      z: Math.cos(a) * Math.cos(e),
      h: Math.sin(e),
    };
  }
  // One pose, any number of radiating points. A negative response inverts polarity.
  function capsule(m, profile = profiles[m.model ?? "cardioid"]) {
    if (typeof profile?.response !== "function")
      throw new TypeError("Unknown microphone profile");
    const dir = axis(m);
    function pickup(point) {
      const dx = point.x - m.x,
        dz = point.z - m.z,
        dh = point.h - m.h;
      const distance = Math.hypot(dx, dz, dh);
      const cosine =
        distance === 0
          ? 1
          : Math.max(
              -1,
              Math.min(1, (dir.x * dx + dir.z * dz + dir.h * dh) / distance),
            );
      const response = profile.response(cosine, m, point);
      return {
        distance,
        delay: distance / 343,
        response,
        amplitude: response / (0.24 + distance),
      };
    }
    return { pickup, bass: profile.bass ?? 0, high: profile.high ?? 0 };
  }
  // Direct sound only. The caller owns the room, routing and output levels.
  function createRack(ac, source, output) {
    const channels = [];
    function connect() {
      const bass = ac.createBiquadFilter();
      bass.type = "lowshelf";
      bass.frequency.value = 330;
      const high = ac.createBiquadFilter();
      high.type = "highshelf";
      high.frequency.value = 1800;
      const delay = ac.createDelay(1);
      const level = ac.createGain();
      level.gain.value = 0;
      const position = ac.createStereoPanner();
      source.connect(bass);
      bass.connect(high);
      high.connect(delay);
      delay.connect(level);
      level.connect(position);
      position.connect(output);
      return { bass, high, delay, level, position };
    }
    function apply(settings, enabled = true) {
      const previous = channels.length;
      while (channels.length < settings.length) channels.push(connect());
      channels.forEach(({ bass, high, delay, level, position }, i) => {
        const m = settings[i];
        if (!m) {
          level.gain.setTargetAtTime(0, ac.currentTime, 0.026);
          return;
        }
        const set = (target, value) => {
          if (i >= previous) target.value = value;
          else target.setTargetAtTime(value, ac.currentTime, 0.026);
        };
        set(position.pan, m.pan ?? 0);
        set(bass.gain, m.bass ?? 0);
        set(high.gain, m.brightness ?? 0);
        set(delay.delayTime, m.delay);
        set(level.gain, enabled ? m.direct : 0);
      });
    }
    function dispose() {
      for (const { bass, position } of channels) {
        source.disconnect(bass);
        position.disconnect();
      }
      channels.length = 0;
    }
    return { apply, dispose };
  }
  return { profiles, axis, capsule, createRack };
})();
if (typeof module !== "undefined" && module.exports)
  module.exports = Microphones;
