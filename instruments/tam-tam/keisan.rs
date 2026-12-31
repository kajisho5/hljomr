// 計算だけで鳴る Tam-tam。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Tam-tam",
    base: 48,
    keys: (36, 60),
    trim: -14.0,
    ..strike(
        Strike {
            shape: Shape::Plate {
                from: 42.0,
                count: 760,
                to: 12000.0,
                tone: &[
                    (42.0, -10.0),
                    (100.0, -2.0),
                    (400.0, 0.0),
                    (1500.0, -3.0),
                    (4000.0, -8.0),
                    (12000.0, -20.0),
                ],
            },
            fade: [0.24, 0.24, 0.065],
            bloom: (2.2, 380.0),
            touch: (9.0, 5.0),
            knock: Knock {
                gain: 0.1,
                hz: 200.0,
                ms: 25.0,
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
