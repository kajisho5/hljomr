// Exercise the optimized preset against the independent switches on every CI build.
const fs = require("node:fs"), assert = require("node:assert/strict");
const { spawnSync } = require("node:child_process");
const run = mode => {
  const r = spawnSync(process.execPath, [__dirname+"/setup.cjs",process.argv[2],mode,__dirname+"/cases.csv"],
    {maxBuffer:16*1024*1024});
  assert.equal(r.status,0,r.stderr.toString());
  assert(r.stdout.some(Boolean));
  return r.stdout;
};
const reference = run("serial");
assert(!reference.equals(run("broken")));
assert(reference.equals(run("batch")));
