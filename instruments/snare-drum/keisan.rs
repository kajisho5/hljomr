// 計算だけで鳴る Snare Drum。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Snare Drum",
    base: 55,
    keys: (43, 67),
    trim: 1.0,
    hall: 1.67,
    ..live(&strikes::SNARE_DRUM)
}
