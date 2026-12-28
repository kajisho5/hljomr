// Portable UTF-8 JSON. Keep one canonical copy of the template data.
const placements = require("./placements");
const references = require("./sources.json");
const rows = placements.list();
for (const row of rows)
  for (const source of row.source) if (!references[source]) throw Error(source);
if (process.argv[2] === "--table") {
  for (const [i, r] of rows.entries()) {
    const spec = r.channels
      .map((m) => [m.x, m.z, m.h].map((v) => +(v * 100).toFixed(1)).join(" / "))
      .join("<br>");
    const refs = r.source
      .map((k) => "[" + k + "](" + references[k] + ")")
      .join(" ");
    console.log(
      [
        i + 1,
        r.instrument,
        r.label,
        r.channels.length,
        r.origin,
        spec,
        r.note,
        refs,
      ].join(" | "),
    );
  }
} else
  console.log(
    JSON.stringify(
      {
        version: 1,
        units: "m",
        axes: { x: "right", z: "away", h: "up" },
        angles: "degrees: yaw 0 +z, 90 +x; pitch 90 up, 270 down",
        notes:
          "仮の開始位置。各楽器の基準点と音源の向き、設置可能な範囲を確認して調整する。",
        references,
        placements: rows,
      },
      null,
      2,
    ),
  );
