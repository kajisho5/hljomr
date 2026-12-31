// 計算だけで鳴る Clavinet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Clavinet",
    base: 57,
    keys: (29, 89),
    trim: 4.6,
    ..pluck(
        Pluck {
            pickup: 0.09,
            point: 0.05,
            width: 0.0016,
            slip: (0.072, 0.0216),
            side: (0.0, 1.0),
            fade: [2.2, 1.8, 0.64],
            damper: 90.0,
            ..STEEL
        },
        AMP,
    )
}
