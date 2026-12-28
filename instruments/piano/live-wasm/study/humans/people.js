"use strict";
// Instrument coordinates only. The shared solver does not know this piano.
const PianoPeople = (() => {
  const player = (change = {}, x = 0.76, z = -0.36) => ({
    floor: { x, z, h: -1 },
    lean: 8,
    ...change,
  });
  const seated = [player()],
    standing = [player({ pose: "standing" })];
  const duet = [player({}, 0.39), player({}, 1.13)];
  const light = [player({ clothing: "light" })],
    heavy = [player({ clothing: "heavy" })];
  const narrow = [player({ shoulders: 0.35 })],
    broad = [player({ shoulders: 0.55 })];
  const front = player({ pose: "listening", lean: 0 }, 0.76, -0.61);
  const choices = {
    seated: ["着席", seated, "empty"],
    empty: ["無人", [], "seated"],
    standing: ["立奏", standing, "seated"],
    duet: ["連弾", duet, "seated"],
    front: ["前に立つ人", [front], "empty"],
    visitor: [
      "着席＋見学者",
      [...seated, player({ pose: "listening", lean: 0, yaw: 90 }, -0.28, 1.18)],
      "seated",
    ],
    lean: ["前傾 28°", [player({ lean: 28 })], "seated"],
    short: ["身長 150 cm", [player({ height: 1.5 })], "seated"],
    tall: ["身長 190 cm", [player({ height: 1.9 })], "seated"],
    narrowBody: ["肩幅 35 cm", narrow, "seated"],
    broadBody: ["肩幅 55 cm", broad, "narrowBody"],
    lightCloth: ["薄手", light, "seated"],
    heavy: ["厚手", heavy, "lightCloth"],
    poseOnly: ["立奏", standing, "seated", true],
    duetOnly: ["連弾", duet, "seated", true],
    sizeOnly: ["肩幅 55 cm", broad, "narrowBody", true],
    clothOnly: ["厚手", heavy, "lightCloth", true],
  };
  const options = Object.fromEntries(
    Object.entries(choices).map(([id, [label, , base, solo]]) => [
      id,
      [
        (solo ? "反射だけ　" : "") +
          label +
          "（比較先 " +
          choices[base][0] +
          "）",
      ],
    ]),
  );
  function pair(id) {
    const b = Object.hasOwn(choices, id) ? choices[id] : choices.seated;
    return [choices[b[2]], b].map(([label, people]) => ({
      label,
      people,
      solo: !!b[3],
    }));
  }
  function shadow(ray, t) {
    ray.level *= t[1];
    ray.bands = (ray.bands || [1, 1, 1]).map((v, j) => v * t[j]);
  }
  // The piano's two direct zones and the diffuse body each have their
  // own shadow. For the keyboard-side wall use both legs of the image ray.
  function apply(selection, channel, receiver, mic, gas, depth, count) {
    if (!selection.people.length) return 0;
    const board = { x: 0.76, z: 1.2, h: -0.04 };
    const origin = { ...board, h: 0 };
    const t = depth / 2 / (receiver.z - origin.z + depth);
    const wall = {
      x: origin.x + t * (receiver.x - origin.x),
      z: origin.z - depth / 2,
      h: t * receiver.h,
    };
    const result = traceHumans(selection.people, board, receiver, [
      [{ x: 0.44, z: 1.44, h: 0 }, receiver],
      [{ x: 1.12, z: 0.78, h: 0 }, receiver],
      [origin, wall, receiver],
    ]);
    const rays = channel.rays;
    shadow(rays[0], result.shadows[0]);
    shadow(rays[1], result.shadows[1]);
    shadow(rays[2], result.transmission);
    shadow(rays[4], result.shadows[2]);
    if (selection.solo) for (const ray of rays) ray.level = 0;
    for (const path of result.scatter) {
      const { response } = mic.pickup(path.centre);
      rays.push({
        delay: path.metres / gas.speed,
        bands: path.gain,
        level: (path.gain[1] * response * (selection.solo ? 8 : 1)) / count,
        hz: path.hz * 10 ** ((-gas.attenuation * path.metres) / 20),
      });
    }
    return result.absorption[1];
  }
  return { options, pair, apply };
})();
