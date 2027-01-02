// 計算だけで鳴る Bass Drum。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Bass Drum",
    base: 33,
    keys: (24, 48),
    trim: 3.7,
    hall: 1.67,
    ..live(&strikes::BASS_DRUM)
}
