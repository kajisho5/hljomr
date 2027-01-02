// 計算だけで鳴る Ride Cymbal。寸法と計算は shared/keisan-strike にある。ここには音量と、鳴らせる範囲だけを置く
Instrument {
    name: "Keisan Ride Cymbal",
    base: 60,
    keys: (48, 72),
    trim: 8.3,
    hall: 1.67,
    ..live(&strikes::RIDE_CYMBAL)
}
