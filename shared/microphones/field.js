"use strict";
// EXP141–150. Optional geometry corrections at control rate. Distances in
// metres. Preserve the sign of pressure at the rear of a figure-eight.
const PickupField = (() => {
  const enabled = (mask, n) => (mask & (1 << (n - 141))) !== 0;
  function shape(
    channel,
    { mask, points, radii, height, lid, pattern, audience, speed },
  ) {
    if (!mask) return channel;
    let weighted = 0,
      total = 0;
    for (let i = 0; i < points.length; i++) {
      const p = points[i],
        ray = channel.rays[i],
        r = p.distance;
      if (enabled(mask, 141)) {
        // RMS slant range across a uniformly radiating disc.
        const far = Math.hypot(r, radii[i] / Math.SQRT2);
        ray.delay += (far - r) / speed;
        ray.level *= (r + 0.24) / (far + 0.24);
      }
      if (enabled(mask, 142)) {
        const alignment = pattern === "omni" ? 1 : Math.abs(p.response);
        ray.tilt -= 4.8 * (1 - alignment) ** 2;
      }
      const w = Math.abs(ray.level);
      weighted += w / (0.06 + r);
      total += w;
    }
    if (enabled(mask, 143) && total > 0) {
      // Only add the missing pressure-gradient term. Wide and narrow
      // already have a distance-dependent shelf in the base profile.
      const gradient =
        pattern === "cardioid" ? 0.5 : pattern === "figure8" ? 1 : 0;
      const q = (gradient * speed * weighted) / (2 * Math.PI * 250 * total);
      channel.bass += Math.min(5, 10 * Math.log10(1 + q * q));
    }
    const [left, front, right, back, floor, ceiling, cover, edge] =
      channel.rays.slice(points.length);
    if (enabled(mask, 144)) {
      cover.level *= 0.6 + 0.4 * lid;
      edge.tilt = -5 * (1 - lid);
      edge.delay += (0.055 * (1 - lid)) / speed;
    }
    if (enabled(mask, 145)) {
      // Grazing incidence reduces the specular floor reflection.
      const normal = Math.min(1, Math.abs(2 + height) / (speed * floor.delay));
      floor.level *= 0.66 + 0.29 * normal;
      floor.tilt = -2 * (1 - normal);
    }
    if (enabled(mask, 146)) {
      for (const ray of [left, right, front, back]) {
        const d = ray.delay * speed;
        ray.level /= Math.sqrt(1 + 0.024 * d);
        ray.tilt = -Math.min(6, 0.12 * d);
      }
    }
    if (enabled(mask, 147)) {
      ceiling.level *= 0.72;
      ceiling.tilt = -3.5;
    }
    if (enabled(mask, 148)) {
      for (const ray of [left, right, front, back, floor]) {
        ray.level *= 1 - 0.34 * audience;
        ray.tilt = (ray.tilt || 0) - 6 * audience;
      }
    }
    if (enabled(mask, 149)) {
      // Map the pan position to a ±45 degree virtual stereo arc.
      channel.pan = Math.sin((channel.pan * Math.PI) / 4);
    }
    return channel;
  }
  function decay(mask, sabine, area, absorption) {
    if (!enabled(mask, 150)) return sabine;
    const a = Math.min(0.999, Math.max(0, absorption / area));
    return a === 0 ? sabine : (sabine * a) / -Math.log1p(-a);
  }
  return { shape, decay };
})();
if (typeof module !== "undefined" && module.exports)
  module.exports = PickupField;
