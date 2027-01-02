// 計算だけで鳴る Handpan。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Handpan",
    base: 57,
    keys: (45, 81),
    trim: 16.8,
    hall: 1.67,
    ..live(&strikes::HANDPAN)
}
