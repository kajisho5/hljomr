// 計算だけで鳴る Koto。弦・柱・胴の計算は keisan-koto/engine にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Koto",
    base: 62,
    keys: (43, 93),
    trim: 27.4,
    ..koto()
}
