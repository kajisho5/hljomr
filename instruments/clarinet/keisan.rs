// 計算だけで鳴る Clarinet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Clarinet",
    base: 65,
    keys: (50, 91),
    trim: 2.6,
    ..cycle(
        Cycle {
            source: Source::Tube {
                open: 1500.0,
                over: 69,
            },
            bright: (1100.0, 4200.0),
            ..TUBE
        },
        PLAIN,
    )
}
