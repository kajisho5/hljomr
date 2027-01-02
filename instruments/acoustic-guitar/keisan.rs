// 計算だけで鳴る Acoustic Guitar。寸法と計算は shared/keisan-pluck にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Acoustic Guitar",
    base: 52,
    keys: (40, 84),
    trim: 29.7,
    hall: 1.0,
    ..live(&plucks::ACOUSTIC)
}
