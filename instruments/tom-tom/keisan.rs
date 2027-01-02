// 計算だけで鳴る Tom-tom。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Tom-tom",
    base: 50,
    keys: (38, 65),
    trim: 2.7,
    hall: 1.67,
    ..live(&strikes::TOM_TOM)
}
