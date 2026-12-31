// 計算だけで鳴る Contrabass Clarinet。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Contrabass Clarinet",
    base: 38,
    keys: (22, 60),
    trim: 0.9,
    ..cycle(
        Cycle {
            source: Source::Tube {
                open: 520.0,
                over: 45,
            },
            bright: (550.0, 2300.0),
            attack: (90.0, 45.0),
            ..TUBE
        },
        PLAIN,
    )
}
