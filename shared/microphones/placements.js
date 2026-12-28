"use strict";
// Positions relative to the named landmark in metres. x right, z away,
// h up. A positive elevation is above the horizontal, 270° points down.
// Geometry and tone choices are our starting points. See PLACEMENTS.md.
const Placements = (() => {
  const rows = [];
  const mic = (
    x,
    z,
    h,
    yaw,
    pitch,
    pan = 0,
    model = "cardioid",
    voicing = "condenser",
    target = "基準点",
  ) => ({ x, z, h, yaw, pitch, pan, model, voicing, target, roll: 0 });
  const front = (
    distance,
    voicing = "condenser",
    model = "cardioid",
    offset = 0,
  ) =>
    mic(
      offset,
      -distance,
      0,
      ((Math.atan2(-offset, distance) * 180) / Math.PI + 360) % 360,
      0,
      0,
      model,
      voicing,
    );
  const pair = (gap, angle, z, h = 0, model = "cardioid") =>
    [-1, 1].map((d) =>
      mic(
        (d * gap) / 2,
        z,
        h,
        (360 + (d * angle) / 2) % 360,
        0,
        d * 0.89,
        model,
      ),
    );
  const add = (id, instrument, label, origin, source, channels, note) =>
    rows.push({ id, instrument, label, origin, source, channels, note });
  const piano = (id, label, channels, note) =>
    add(
      "piano-" + id,
      "グランドピアノ",
      label,
      "鍵盤側左端・弦面",
      ["piano", "stereo"],
      channels,
      note,
    );
  piano(
    "split",
    "低音・高音の弦上",
    [
      mic(0.5, 1.46, 0.23, 330, 288, -0.76, "cardioid", "condenser", "低音駒"),
      mic(1.1, 0.81, 0.19, 145, 285, 0.76, "cardioid", "condenser", "高音弦"),
    ],
    "音域ごとの輪郭。中央の音が薄くならないか確認。",
  );
  piano(
    "ab",
    "A/B 30 cm・無指向",
    [-1, 1].map((d) =>
      mic(0.84 + d * 0.15, 0.91, 0.28, 0, 270, d * 0.87, "omni"),
    ),
    "外側の主マイク案を弦上に移した近接配置。",
  );
  const down = (angle, d) =>
    mic(0.87, 0.99, 0.29, d > 0 ? 90 : 270, 270 + angle / 2, d * 0.85);
  piano(
    "xy",
    "X/Y 90°・同一点",
    [-1, 1].map((d) => down(90, d)),
    "左右のカプセルを同一点と近似。実物は上下に重ねる。",
  );
  piano(
    "ortf",
    "ORTF 17 cm・110°",
    [-1, 1].map((d) => ({ ...down(110, d), x: 0.865 + 0.085 * d })),
    "カーブの内側。全開から始め、モノでも確認。",
  );
  piano(
    "attack",
    "打弦寄り・近接ペア",
    [-1, 1].map((d) => mic(0.84 + 0.3 * d, 0.7, 0.14, 180, 304, d * 0.74)),
    "ハンマーと鍵盤の機構音が強すぎたら距離を広げる。",
  );
  piano(
    "under",
    "響板下・中央",
    [mic(0.81, 1.16, -0.27, 0, 90, 0, "wide", "condenser", "響板裏")],
    "床反射を含む下面の比較用。",
  );
  piano(
    "four",
    "弦上2本＋響板下2本",
    [
      ...rows[0].channels,
      ...[-1, 1].map((d) =>
        mic(
          0.74 + d * 0.21,
          1.11,
          -0.31,
          0,
          90,
          d * 0.55,
          "omni",
          "flat",
          "響板裏",
        ),
      ),
    ],
    "上下の極性と時間差をソロと全体で確認する試作配置。",
  );
  const solo = (id, name, origin, source, distance, second, point, notes) => {
    add(id + "-spot", name, "近接", origin, [source], [front(distance)], notes);
    add(
      id + "-blend",
      name,
      "全体の響き",
      point,
      [source],
      [front(second, "condenser", "wide")],
      "距離を広げた比較案。周囲の楽器の被りも確認。",
    );
  };
  solo(
    "violin",
    "バイオリン",
    "駒と指板の間",
    "violin",
    0.12,
    0.85,
    "表板中央",
    "弓の軌道を避け、低音を増やすならf字孔側へ。",
  );
  solo(
    "viola",
    "ビオラ",
    "弓と駒の間",
    "viola",
    0.18,
    0.9,
    "表板中央",
    "弓の擦過音と胴のバランスを取る。",
  );
  solo(
    "cello",
    "チェロ",
    "駒と指板の間",
    "cello",
    0.18,
    1.1,
    "表板中央",
    "胴の響きを増やす場合はf字孔側へ。",
  );
  solo(
    "bass",
    "コントラバス",
    "駒の下・表板側",
    "double-bass",
    0.14,
    1.25,
    "駒中央",
    "ピチカートのアタックと低域を調整。",
  );
  solo(
    "guitar",
    "アコースティックギター",
    "指板端とサウンドホールの間",
    "guitar",
    0.25,
    0.7,
    "胴とネックの接合部",
    "ホールの真正面を避ける。",
  );
  add(
    "guitar-ab",
    "アコースティックギター",
    "ネックと胴",
    "指板端",
    ["guitar", "stereo"],
    pair(0.34, 0, -0.42, 0, "omni"),
    "左右をネック方向とブリッジ方向へ。モノ互換性を確認。",
  );
  solo(
    "banjo",
    "バンジョー",
    "ネックとヘッドの接合部",
    "banjo",
    0.22,
    0.55,
    "ヘッド中央",
    "指とヘッドの割合で狙いを変える。",
  );
  add(
    "harp-pair",
    "ハープ",
    "全体 A/B",
    "響板中央",
    ["harp", "stereo"],
    pair(0.5, 0, -2, 0, "omni"),
    "フルサイズのペダルハープを想定。",
  );
  add(
    "harp-close",
    "ハープ",
    "近接・高低",
    "響板中央",
    ["harp"],
    [-1, 1].map((d) => mic(0, -0.38, d * 0.39, 0, 0, d * 0.5)),
    "高低の弦群を分ける試作。",
  );
  for (const [id, name] of [
    ["clarinet", "クラリネット"],
    ["oboe", "オーボエ"],
    ["bassoon", "ファゴット"],
  ]) {
    solo(
      id,
      name,
      "ベルから管長の約1/3にある指孔",
      id,
      0.18,
      0.75,
      "管体中央",
      "ベルと指孔の両方の放射を含める。",
    );
  }
  solo(
    "flute",
    "フルート",
    "歌口と左手の中間",
    "flute",
    0.09,
    0.8,
    "管体中央",
    "息の流れを外す。",
  );
  solo(
    "sax",
    "サクソフォン",
    "ベルの脇・奏者の右側",
    "sax",
    0.23,
    0.8,
    "ベルとキーの中間",
    "ベルの軸から外し、キー側の放射も拾う。",
  );
  for (const [id, name] of [
    ["trumpet", "トランペット"],
    ["trombone", "トロンボーン"],
  ]) {
    add(
      id + "-angle",
      name,
      "斜め前方",
      "ベル中心",
      ["brass"],
      [front(0.4, "condenser", "cardioid", 0.13)],
      "軸外で鋭い成分を調整。",
    );
    add(
      id + "-warm",
      name,
      "離したリボン",
      "ベル中心",
      ["brass"],
      [front(0.92, "ribbon", "figure8", 0.32)],
      "吹き出しの風と背面の反射を避ける。",
    );
  }
  for (const [id, name] of [
    ["eg", "ギターアンプ"],
    ["eb", "ベースアンプ"],
  ]) {
    add(
      id + "-close",
      name,
      "グリル近接",
      "コーンの中央と縁の中間",
      ["cab"],
      [front(0.04, "dynamic")],
      "ユニットの位置を確認。",
    );
    add(
      id + "-edge",
      name,
      "周辺・斜め",
      "コーンの縁",
      ["cab"],
      [front(0.14, "dynamic", "cardioid", 0.09)],
      "高域の変化を距離と角度で比較。",
    );
  }
  const snare = mic(
    0,
    -0.135,
    0.05,
    0,
    338,
    0,
    "cardioid",
    "dynamic",
    "打面中央",
  );
  add(
    "snare-top",
    "スネア",
    "打面",
    "打面中心",
    ["snare"],
    [snare],
    "14インチ想定。リムから内側約4 cm、上5 cm。",
  );
  add(
    "snare-dual",
    "スネア",
    "上下",
    "打面中心",
    ["snare"],
    [snare, mic(0, -0.1, -0.2, 0, 27, 0, "cardioid", "dynamic", "響き線")],
    "胴深さ15 cmを仮定。下面の極性反転を試してモノで確認。",
  );
  add(
    "kick-in",
    "キック",
    "内部",
    "フロントのポート",
    ["kick"],
    [mic(0, 0.19, 0, 12, 0, 0, "cardioid", "dynamic", "ビーター")],
    "打面寄り。風圧と機械への干渉に注意。",
  );
  add(
    "kick-out",
    "キック",
    "外側",
    "フロントのポート",
    ["kick"],
    [front(0.14, "dynamic", "cardioid", 0.07)],
    "穴の気流を避けて低域を調整。",
  );
  for (const [id, name, h] of [
    ["tom", "タム", 0.08],
    ["hat", "ハイハット", 0.15],
  ]) {
    add(
      id + "-rim",
      name,
      "縁の上",
      "奏者側の縁",
      ["kit"],
      [
        mic(
          0,
          0.035,
          h,
          0,
          310,
          0,
          "cardioid",
          id === "tom" ? "dynamic" : "condenser",
        ),
      ],
      "スティックとシンバルの可動域を避ける。",
    );
  }
  const overhead = [-1, 1].map((d) =>
    mic(d * 0.38, 0, 1.05, 0, 270, d * 0.88, "wide"),
  );
  add(
    "kit-ab",
    "ドラムセット",
    "オーバーヘッド A/B",
    "スネア打面中央",
    ["kit"],
    overhead,
    "スネアまでの距離を左右で揃える。",
  );
  add(
    "kit-four",
    "ドラムセット",
    "全体＋キック＋スネア",
    "スネア打面中央",
    ["kit", "kick", "snare"],
    [
      ...overhead,
      snare,
      mic(0.34, 0.68, -0.4, 180, 0, 0, "cardioid", "dynamic", "キック前面"),
    ],
    "キック位置は仮定。実際のドラム配置に合わせる。",
  );
  add(
    "voice-close",
    "ボーカル",
    "近接",
    "口元",
    ["voice"],
    [front(0.102)],
    "ポップガードを置いて息を避ける。",
  );
  add(
    "voice-room",
    "ボーカル",
    "離して収音",
    "口元",
    ["voice"],
    [front(0.305)],
    "近接効果と息の量を比較。",
  );
  for (const [id, name] of [
    ["choir", "合唱"],
    ["orchestra", "オーケストラ"],
  ]) {
    add(
      id + "-ab",
      name,
      "メイン A/B",
      "前列中央・頭の高さ",
      [id, "stereo"],
      pair(0.5, 0, -2, 1.3, "omni"),
      "会場と編成に応じて高さ・距離を調整。",
    );
    add(
      id + "-ortf",
      name,
      "メイン ORTF",
      "前列中央・頭の高さ",
      [id, "stereo"],
      pair(0.17, 110, -2, 1.1),
      "開き角110°、中央を基準に左右55°。",
    );
  }
  const ids = Object.fromEntries(rows.map((row) => [row.id, row]));
  function get(id) {
    if (!Object.hasOwn(ids, id)) throw new RangeError("placement");
    return JSON.parse(JSON.stringify(ids[id]));
  }
  return { get, list: () => rows.map((row) => get(row.id)) };
})();
if (typeof module !== "undefined" && module.exports)
  module.exports = Placements;
