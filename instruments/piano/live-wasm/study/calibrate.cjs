// Offline fitting only. Accept numeric single-note measurements, never audio.
// f2/(2 f1) squared = (1+4 B)/(1+B). T60 is amplitude decay by 60 dB.
// For a power-law impact F=k*x^p, contact time scales as k^(-1/(p+1)).
const assert = require("node:assert/strict");
const fs = require("node:fs");
function fit(f1, f2, t60, ms, referenceMs) {
  if (![f1, f2, t60, ms, referenceMs].every((v) => Number.isFinite(v) && v > 0))
    throw Error("invalid measurement");
  const q = (f2 / (2 * f1)) ** 2;
  if (q < 1 || q >= 4) throw Error("incompatible partial frequencies");
  return [(q - 1) / (4 - q), Math.log(1000) / t60, (referenceMs / ms) ** 3.45];
}
if (process.argv[2] === "--test") {
  const [b, loss, stiffness] = fit(
    110,
    220 * Math.sqrt(1.004 / 1.001),
    6,
    3,
    3,
  );
  assert(
    Math.abs(b - 0.001) < 1e-12 &&
      Math.abs(Math.exp(-6 * loss) - 0.001) < 1e-12,
  );
  assert.equal(stiffness, 1);
  assert.throws(() => fit(110, 210, 6, 3, 3));
  assert.throws(() => fit(110, 220, 0, 3, 3));
} else {
  const refs = new Map(
    fs
      .readFileSync(__dirname + "/survey.csv", "utf8")
      .trim()
      .split("\n")
      .slice(1)
      .map((row) => {
        const a = row.split(",");
        return [a[0] + "," + a[1], Number(a[13])];
      }),
  );
  const [header, ...rows] = fs
    .readFileSync(process.argv[2], "utf8")
    .trim()
    .split(/\r?\n/);
  assert.equal(header, "midi,velocity,f1_Hz,f2_Hz,t60_s,contact_ms");
  console.log("midi,velocity,B,loss_per_s,stiffness_multiplier");
  for (const row of rows) {
    const data = row.split(",").map(Number);
    assert.equal(data.length, 6);
    const [key, v, ...measures] = data;
    const ref = refs.get(key + "," + v);
    assert(ref, "no matching reference strike");
    console.log([key, v, ...fit(...measures, ref)].join(","));
  }
}
