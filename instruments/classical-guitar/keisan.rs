// 計算だけで鳴る Classical Guitar。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Classical Guitar",
    base: 55,
    keys: (40, 84),
    trim: 3.6,
    ..pluck(NYLON, GUITAR)
}
