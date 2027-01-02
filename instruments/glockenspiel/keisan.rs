// 計算だけで鳴る Glockenspiel。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Glockenspiel",
    base: 84,
    keys: (79, 108),
    hall: 2.0,
    trim: 7.5,
    ..strike(METAL, STAND)
}
