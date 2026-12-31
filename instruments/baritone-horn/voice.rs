// EXP-BRH-002 · revised research parameters, not measured constants.
Setup {
    code: "BRH",
    midi: 50,
    gain: 0.120959,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 220, cup_hz: 590, opening: 565 },
        brightness: 1.47,
        breath: 0.023,
        formant: 627.0,
        attack: 0.016,
        detune: 0.0,
    },
}
