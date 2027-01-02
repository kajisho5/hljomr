// 計算だけで鳴る Floor Tom。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Floor Tom",
    base: 43,
    keys: (33, 55),
    trim: 3.3,
    hall: 1.67,
    ..live(&strikes::FLOOR_TOM)
}
