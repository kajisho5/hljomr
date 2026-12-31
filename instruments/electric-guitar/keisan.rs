// 計算だけで鳴る Electric Guitar。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Electric Guitar",
    base: 55,
    keys: (40, 88),
    trim: 4.7,
    ..pluck(
        Pluck {
            pickup: 0.16,
            side: (0.15, 0.7),
            fade: [0.64, 0.56, 0.19],
            damper: 60.0,
            ..STEEL
        },
        AMP,
    )
}
