// 計算だけで鳴る E-flat Clarinet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan E-flat Clarinet",
    base: 74,
    keys: (55, 96),
    trim: 3.1,
    ..cycle(
        Cycle {
            source: Source::Tube {
                open: 1900.0,
                over: 75,
            },
            bright: (1500.0, 5200.0),
            ..TUBE
        },
        PLAIN,
    )
}
