// 計算だけで鳴る Banjo。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Banjo",
    base: 59,
    keys: (48, 86),
    trim: 10.1,
    ..pluck(
        Pluck {
            point: 0.11,
            fade: [5.4, 2.6, 0.48],
            slip: (0.054, 0.018),
            knock: Knock {
                gain: 0.26,
                hz: 2500.0,
                ms: 5.0,
            },
            ..STEEL
        },
        DRUMHEAD,
    )
}
