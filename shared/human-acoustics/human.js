"use strict";
// Optional adapter for a web host. All dimensions in metres, angles in degrees.
// The host owns mic directivity, source levels, room decay and audio nodes.
const HumanAcoustics = (() => {
  function create(bytes) {
    const core = new WebAssembly.Instance(new WebAssembly.Module(bytes))
      .exports;
    const poses = ["seated", "standing", "listening"];
    const fabrics = ["light", "regular", "heavy"];
    const point = (p) => {
      if (![p.x, p.z, p.h].every(Number.isFinite))
        throw new RangeError("position");
      return p;
    };
    function path(a, b, full) {
      const ptr = core.path(a.x, a.z, a.h, b.x, b.z, b.h, full);
      if (!ptr) throw new RangeError("segment");
      return new Float64Array(core.memory.buffer, ptr, full ? 30 : 3);
    }
    function combine(out, values) {
      for (let j = 0; j < 3; j++) out[j] *= values[j];
    }
    // Each optional route is a polyline, e.g. source -> wall -> receiver.
    return function trace(people, source, receiver, routes = []) {
      point(source);
      point(receiver);
      for (const route of routes) {
        if (route.length < 2) throw new RangeError("route");
        route.forEach(point);
      }
      const transmission = [1, 1, 1],
        absorption = [0, 0, 0],
        scatter = [];
      const shadows = routes.map(() => [1, 1, 1]);
      for (const person of people) {
        const { x, z, h } = point(person.floor);
        const {
          yaw = 0,
          lean = 0,
          height = 1.7,
          shoulders = 0.44,
          pose = "seated",
          clothing = "regular",
        } = person;
        if (
          ![yaw, lean, height, shoulders].every(Number.isFinite) ||
          !core.prepare(
            x,
            z,
            h,
            yaw,
            lean,
            height,
            shoulders,
            poses.indexOf(pose),
            fabrics.indexOf(clothing),
          )
        ) {
          throw new RangeError("human geometry");
        }
        const out = path(source, receiver, true);
        combine(transmission, out);
        for (let j = 0; j < 3; j++) absorption[j] += out[3 + j];
        for (let i = 6; i < 30; i += 8) {
          scatter.push({
            centre: { x: out[i], z: out[i + 1], h: out[i + 2] },
            metres: out[i + 3],
            gain: [out[i + 4], out[i + 5], out[i + 6]],
            hz: out[i + 7],
          });
        }
        routes.forEach((line, i) => {
          for (let j = 1; j < line.length; j++)
            combine(shadows[i], path(line[j - 1], line[j], false));
        });
      }
      return { transmission, absorption, scatter, shadows };
    };
  }
  return { create };
})();
if (typeof module !== "undefined" && module.exports)
  module.exports = HumanAcoustics;
