// 計算だけで鳴る Oud。寸法と計算は shared/keisan-pluck にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Oud",
    base: 50,
    keys: (36, 79),
    trim: 34.2,
    hall: 1.0,
    ..live(&plucks::OUD)
}
