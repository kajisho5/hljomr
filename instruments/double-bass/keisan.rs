// 計算だけで鳴る Double Bass。寸法と計算は shared/keisan-bow にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Double Bass",
    base: 40,
    keys: (28, 67),
    trim: 51.9,
    hall: 1.67,
    ..live(&bows::BASS)
}
