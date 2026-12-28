// Synthetic load fixture. 120 BPM, 480 ticks/beat. One tick is 50 frames
// at 48 kHz, so 128 ticks = 6400 frames. SMF format 0, one piano channel.
const fs = require("node:fs");
const cycles = Number(process.argv[3] ?? 36);
if (!Number.isInteger(cycles) || cycles < 1 || cycles > 270)
  throw RangeError("choose 1 to 270 retriggers");
const track = [0, 0xff, 0x51, 3, 7, 161, 32, 0, 0xb0, 64, 127];
function chord(status, value, wait) {
  for (let k = 21; k <= 108; ++k)
    track.push(k === 21 ? wait : 0, status, k, value);
}
for (let i = 0; i < cycles; i++) {
  chord(0x90, 120, i ? 8 : 0);
  chord(0x80, 64, 120);
}
track.push(8, 0xb0, 64, 0, 0, 0xff, 0x2f, 0);
const header = Buffer.from(
  "4d546864000000060000000101e04d54726b00000000",
  "hex",
);
header.writeUInt32BE(track.length, 18);
fs.writeFileSync(process.argv[2], Buffer.concat([header, Buffer.from(track)]), {
  flag: "wx",
});
