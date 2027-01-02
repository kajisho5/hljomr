// 計算だけで鳴る Violin。寸法と計算は shared/keisan-bow にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Violin",
    base: 69,
    keys: (55, 100),
    trim: 55.4,
    hall: 1.5,
    ..live(&bows::VIOLIN)
}
