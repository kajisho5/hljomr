// 計算だけで鳴る Flute。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Flute",
    base: 74,
    keys: (60, 98),
    trim: 3.2,
    ..cycle(JET, PLAIN)
}
