// 計算だけで鳴る Taiko。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Taiko",
    base: 38,
    keys: (26, 53),
    trim: 3.9,
    hall: 1.67,
    ..live(&strikes::TAIKO)
}
