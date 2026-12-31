// 計算だけで鳴る Clavichord。値は設計値で、実機の測定値ではない
Instrument {
    name: "Keisan Clavichord",
    base: 60,
    keys: (36, 89),
    trim: 7.2,
    ..pluck(
        Pluck {
            strings: &[(0.0, 1.0), (0.03, 0.9)],
            point: 0.03,
            width: 0.0016,
            slip: (0.09, 0.0452),
            fade: [3.5, 1.6, 0.4],
            knock: Knock {
                gain: 0.22,
                hz: 1500.0,
                ms: 8.0,
            },
            ..STEEL
        },
        Body {
            direct: 0.12,
            peaks: &[(210.0, 12.0, -2.0), (380.0, 16.0, 2.0), (560.0, 18.0, 2.0)],
            crowd: (700.0, 0.018, 0.035),
            tone: &[
                (120.0, -13.6),
                (450.0, 1.4),
                (2000.0, 6.1),
                (4000.0, 4.3),
                (12000.0, -2.7),
            ],
        },
    )
}
