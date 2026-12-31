// 計算だけで鳴る Shamisen。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Shamisen",
    base: 57,
    keys: (47, 84),
    trim: 15.0,
    ..pluck(
        Pluck {
            point: 0.09,
            width: 0.002,
            slip: (0.054, 0.0216),
            fade: [6.7, 3.5, 0.64],
            sawari: (0.5, 0.02),
            knock: Knock {
                gain: 0.99,
                hz: 900.0,
                ms: 11.0,
            },
            ..NYLON
        },
        DRUMHEAD,
    )
}
