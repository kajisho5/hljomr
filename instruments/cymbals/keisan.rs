// 計算だけで鳴る Clash Cymbals。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Clash Cymbals",
    base: 60,
    keys: (48, 72),
    trim: -12.6,
    ..strike(
        Strike {
            shape: Shape::Plate {
                from: 80.0,
                count: 760,
                to: 15500.0,
                tone: &[
                    (80.0, -20.0),
                    (300.0, -10.0),
                    (1200.0, -3.0),
                    (4000.0, 0.0),
                    (12000.0, -6.0),
                ],
            },
            fade: [0.75, 0.28, 0.026],
            bloom: (2.0, 90.0),
            touch: (2.5, 1.2),
            knock: Knock {
                gain: 0.4,
                hz: 3000.0,
                ms: 18.0,
            },
            ..PLATE
        },
        Body {
            direct: 0.9,
            peaks: &[],
            crowd: (500.0, 0.01, 0.2),
            tone: &[(60.0, 0.0), (16000.0, 0.0)],
        },
    )
}
