// 計算だけで鳴る Electric Piano。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Electric Piano",
    base: 60,
    keys: (28, 100),
    trim: 17.9,
    hall: 1.67,
    ..live(&strikes::ELECTRIC_PIANO)
}
