// EXP-ATB-002 · revised research parameters, not measured constants.
Setup {
    code: "ATB",
    midi: 60,
    gain: 0.112606,
    model: Model::Pipe {
        driver: Driver::Lip { cup_hz: 740, opening: 265 },
        brightness: 1.8,
        breath: 0.021,
        formant: 1080.0,
        attack: 0.011,
        detune: 0.0,
    },
}
