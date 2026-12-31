// 計算だけで鳴る Oboe。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Oboe",
    base: 74,
    keys: (58, 91),
    trim: 3.5,
    ..cycle(
        Cycle {
            source: Source::Cone {
                lost: 0.085,
                open: 1300.0,
            },
            bright: (2600.0, 6500.0),
            vibrato: (5.2, 9.0, 0.7),
            range: 14.0,
            ..CONE
        },
        PLAIN,
    )
}
