// The caller provides the listening room's SMF reader. Never print a score to a terminal.
const fs = require("node:fs");
const vm = require("node:vm");
const assert = require("node:assert/strict");
assert(!process.stdout.isTTY);
const parse = vm.runInNewContext(fs.readFileSync(process.argv[2],"utf8")+"\nscoreNotes");
const bytes=fs.readFileSync(0);
const data=parse(bytes.buffer.slice(bytes.byteOffset,bytes.byteOffset+bytes.byteLength));
assert.equal(data.notes.length,data.events.filter(e=>e[1]===1).length);
assert(data.notes.every(n=>n.t<=n.up && n.up<=n.off && n.off<=data.seconds));
process.stdout.write(JSON.stringify([Math.round(data.seconds*48000),data.events]));
