"use strict";
// Positions in metres, angles in degrees. No instrument or DOM dependencies.
const Microphones = (() => {
  // First-order pressure + gradient. Two shelf approximations for direct sound,
  // evaluated only when geometry changes, never in the sample loop.
  function directional(name, gradient, rearLoss) {
    return {
      name,
      response: (cos) => 1 - gradient + gradient * cos,
      tone(cos, distance) {
        const inverseKr = 343 / (2 * Math.PI * 330 * Math.max(0.03, distance));
        const boost = 10 * Math.log10(1 + (gradient * cos * inverseKr) ** 2);
        return { bass: Math.min(6, boost), high: -rearLoss * (1 - cos) / 2 };
      },
    };
  }
  const profiles = {
    cardioid: {
      name: "単一指向性",
      response: (cos) => (1 + cos) * 0.5,
      bass: 0,
      high: 0,
    },
    omni: { name: "無指向性", response: () => 1, bass: 0, high: 0 },
    figure8: { name: "双指向性", response: (cos) => cos, bass: 0, high: 0 },
    wide: directional("広角カーディオイド", 0.25, 3),
    narrow: directional("スーパーカーディオイド", 0.65, 6),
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
      const tone = profile.tone?.(cosine, distance);
      return {
        bass: tone?.bass ?? 0,
        high: tone?.high ?? 0,
        distance,
        delay: distance / 343,
        response,
        amplitude: response / (0.24 + distance),
      };
    }
    return { pickup, bass: profile.bass ?? 0, high: profile.high ?? 0 };
  }
  // Voicing hypotheses, independent of the existing polar patterns.
  // Shelf gains and peak gain in dB, centre frequency in Hz.
  const voicings = {
    flat:      { name: "補正なし",       low: 0,    high: 0,    center: 3200, q: 1,    peak: 0 },
    condenser: { name: "コンデンサー",   low: -0.4, high: 2.7,  center: 6800, q: 0.9,  peak: 1.6 },
    dynamic:   { name: "ダイナミック",   low: -2.8, high: -3.8, center: 3100, q: 1.15, peak: 5.5 },
    ribbon:    { name: "リボン",         low: 1.6,  high: -6,   center: 650,  q: 0.8,  peak: 1.1 },
  };

  // Shared by the real-time rack and isolated offline comparisons.
  function toneStage(ac) {
    const bass = ac.createBiquadFilter();
    bass.type = "lowshelf";
    bass.frequency.value = 330;
    const high = ac.createBiquadFilter();
    high.type = "highshelf";
    high.frequency.value = 1800;
    const peak = ac.createBiquadFilter();
    peak.type = "peaking";
    bass.connect(high);
    high.connect(peak);
    function apply({ voicing = "flat", bass: low = 0, brightness = 0 }, set) {
      const v = voicings[voicing];
      if (!Object.hasOwn(voicings, voicing)) throw new TypeError("Unknown microphone voicing");
      set(bass.gain, low + v.low);
      set(high.gain, brightness + v.high);
      set(peak.frequency, v.center);
      set(peak.Q, v.q);
      set(peak.gain, v.peak);
    }
    return { input: bass, output: peak, apply };
  }

  // Direct sound only. The caller owns the room, routing and output levels.
  function createRack(ac, source, output) {
    const channels = [];
    function connect() {
      const tone = toneStage(ac);
      const delay = ac.createDelay(1);
      const level = ac.createGain();
      level.gain.value = 0;
      const position = ac.createStereoPanner();
      source.connect(tone.input);
      tone.output.connect(delay);
      delay.connect(level);
      level.connect(position);
      position.connect(output);
      return { tone, delay, level, position };
    }
    function apply(settings, enabled = true) {
      const previous = channels.length;
      while (channels.length < settings.length) channels.push(connect());
      channels.forEach(({ tone, delay, level, position }, i) => {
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
        tone.apply(m, set);
        set(delay.delayTime, m.delay);
        set(level.gain, enabled ? m.direct : 0);
      });
    }
    function dispose() {
      for (const { tone, position } of channels) {
        source.disconnect(tone.input);
        position.disconnect();
      }
      channels.length = 0;
    }
    return { apply, dispose };
  }
  return { profiles, axis, capsule, createRack, voicings, toneStage };
})();
if (typeof module !== "undefined" && module.exports)
  module.exports = Microphones;
