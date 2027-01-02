// 計算だけで鳴る Crash Cymbal。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Crash Cymbal",
    base: 60,
    keys: (48, 72),
    trim: 14.6,
    hall: 1.67,
    ..live(&strikes::CRASH_CYMBAL)
}
