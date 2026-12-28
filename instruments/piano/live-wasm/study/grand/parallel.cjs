// Compare independent takes. Splitting one instrument would break reciprocal coupling.
const fs = require("node:fs"),
  assert = require("node:assert/strict");
const { Worker, workerData, parentPort } = require("node:worker_threads");
function play(wasm, mask, coupling = 1) {
  const m = new WebAssembly.Instance(wasm).exports;
  const p = m.init(48000, 2, coupling);
  assert(
    p &&
      m.registers(7) &&
      m.study(511) &&
      m.horizon(0xffffffff, 262143, 36, 1) &&
      m.resonance(1048575) &&
      m.treble(15) &&
      m.grand(mask),
  );
  const pcm = new Float32Array(3 * 115200);
  const view = new Float32Array(m.memory.buffer, p, 384);
  m.event(64, 0, 127);
  for (const key of [33, 60, 96]) m.event(1, key, 87);
  for (let i = 0; i < pcm.length; i += 384) {
    m.render(0, 128);
    pcm.set(view, i);
  }
  assert(pcm.every(Number.isFinite) && pcm.some((x) => x !== 0));
  return pcm;
}
if (parentPort) {
  const pcm = play(workerData.wasm, workerData.mask);
  parentPort.postMessage(pcm, [pcm.buffer]);
} else {
  const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
  const masks = [0, 1048575];
  const uncoupled = play(wasm, 1048575, 0);
  const t = performance.now();
  const a = masks.map((mask) => play(wasm, mask)),
    mid = performance.now();
  Promise.all(
    masks.map(
      (mask) =>
        new Promise((resolve, reject) => {
          const worker = new Worker(__filename, { workerData: { wasm, mask } });
          worker.once("message", resolve);
          worker.once("error", reject);
          worker.once("exit", (code) => {
            if (code) reject(Error("exit " + code));
          });
        }),
    ),
  )
    .then((b) => {
      const end = performance.now();
      let diff = 0,
        energy = 0;
      for (let i = 0; i < uncoupled.length; i++) {
        diff += (uncoupled[i] - a[1][i]) ** 2;
        energy += a[1][i] ** 2;
      }
      assert(diff > 0);
      console.log("coupling_change_db", 10 * Math.log10(diff / energy));
      b.forEach((x, i) =>
        assert(Buffer.from(x.buffer).equals(Buffer.from(a[i].buffer))),
      );
      console.log(
        "serial_ms",
        mid - t,
        "parallel_ms",
        end - mid,
        "both matched",
      );
    })
    .catch((e) => {
      console.error(e);
      process.exitCode = 1;
    });
}
