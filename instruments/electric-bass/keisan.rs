// 計算だけで鳴る Electric Bass。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Electric Bass",
    base: 36,
    keys: (28, 67),
    trim: 6.7,
    ..pluck(
        Pluck {
            pickup: 0.19,
            point: 0.2,
            width: 0.008,
            slip: (0.216, 0.0812),
            side: (0.12, 0.7),
            fade: [0.8, 1.1, 1.3],
            stiff: 0.00012,
            damper: 40.0,
            ..STEEL
        },
        Body {
            direct: 1.0,
            peaks: &[],
            crowd: (300.0, 0.0, 0.1),
            tone: &[
                (40.0, -3.0),
                (90.0, 1.0),
                (700.0, 0.0),
                (1800.0, 0.0),
                (3500.0, -10.0),
                (7000.0, -34.0),
            ],
        },
    )
}
