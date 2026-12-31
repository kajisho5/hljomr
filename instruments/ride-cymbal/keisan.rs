// 計算だけで鳴る Ride Cymbal。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Ride Cymbal",
    base: 60,
    keys: (48, 72),
    trim: 9.2,
    ..strike(
        Strike {
            shape: Shape::Plate {
                from: 110.0,
                count: 640,
                to: 15000.0,
                tone: &[
                    (110.0, -22.0),
                    (400.0, -12.0),
                    (1500.0, -5.0),
                    (3500.0, 0.0),
                    (8000.0, -3.0),
                    (14000.0, -12.0),
                ],
            },
            fade: [0.9, 0.4, 0.026],
            bloom: (0.25, 60.0),
            touch: (0.25, 0.09),
            knock: Knock {
                gain: 0.25,
                hz: 6500.0,
                ms: 4.0,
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
