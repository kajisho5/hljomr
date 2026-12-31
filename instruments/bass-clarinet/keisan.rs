// 計算だけで鳴る Bass Clarinet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Bass Clarinet",
    base: 50,
    keys: (34, 77),
    trim: 1.7,
    ..cycle(
        Cycle {
            source: Source::Tube {
                open: 850.0,
                over: 57,
            },
            bright: (700.0, 3000.0),
            ..TUBE
        },
        PLAIN,
    )
}
