// Build a standalone classic script for the static trial room. Instantiate
// only on the first request involving people. Keep the binary out of Git.
const fs = require("node:fs");
const wasm = fs.readFileSync(
  __dirname + "/target/wasm32-unknown-unknown/release/human_acoustics.wasm",
);
const api = require("./human.js");
api.create(wasm)([], { x: 0, z: 0, h: 0 }, { x: 1, z: 2, h: 3 });
process.stdout.write(fs.readFileSync(__dirname + "/human.js", "utf8"));
process.stdout.write(`
const traceHumans = (() => {
  let run;
  return (...args) => {
    if (!run) run = HumanAcoustics.create(Uint8Array.from(atob("${wasm.toString("base64")}"),c=>c.charCodeAt(0)));
    return run(...args);
  };
})();
`);
