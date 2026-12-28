"use strict";
// Headphone audition only. Simulate two virtual front speakers at ±30°.
// No personalized HRTF. Same-side path plus a low-passed contralateral path.
const Monitor = (() => {
  function geometry(temp, rh, radius = 0.0875, angle = 30) {
    if (!(
      radius > 0 &&
      radius <= 0.13 &&
      angle >= 0 &&
      angle <= 90 &&
      temp >= 10 &&
      temp <= 35 &&
      rh >= 25 &&
      rh <= 80
    ))
      throw new RangeError("monitor geometry");
    const a = (angle * Math.PI) / 180;
    const speed = 331.3 + 0.606 * temp + 0.0124 * rh;
    return {
      delay: (radius * (Math.sin(a) + a)) / speed,
      cutoff: speed / (2 * Math.PI * radius),
      level: 0.28,
    };
  }
  function output(ac, bus) {
    const straight = ac.createGain(),
      split = ac.createChannelSplitter(2);
    bus.connect(straight);
    straight.connect(ac.destination);
    bus.connect(split);
    const opposite = [0, 1].map((channel) => {
      const delay = ac.createDelay(0.01),
        shadow = ac.createBiquadFilter(),
        gain = ac.createGain(),
        pan = ac.createStereoPanner();
      shadow.type = "lowpass";
      shadow.Q.value = -3;
      pan.pan.value = channel === 0 ? 1 : -1;
      split.connect(delay, channel);
      delay.connect(shadow);
      shadow.connect(gain);
      gain.connect(pan);
      pan.connect(ac.destination);
      return { delay, shadow, gain, pan };
    });
    return {
      apply(state, set) {
        const p = geometry(state.capture.temp, state.capture.rh);
        const mix = state.enabled ? p.level : 0;
        set(straight.gain, 1 / (1 + mix));
        for (const c of opposite) {
          set(c.gain.gain, mix / (1 + mix));
          set(c.delay.delayTime, p.delay);
          set(c.shadow.frequency, p.cutoff);
        }
      },
      dispose() {
        straight.disconnect();
        split.disconnect();
        for (const c of opposite) c.pan.disconnect();
      },
    };
  }
  return { geometry, output };
})();
if (typeof module !== "undefined" && module.exports) module.exports = Monitor;
