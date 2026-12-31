// EXP-TUB-002 · revised research parameters, not measured constants.
Setup {
    code: "TUB",
    midi: 36,
    gain: 0.124,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 450, cup_hz: 276, opening: 490 },
        brightness: 1.21,
        breath: 0.035,
        formant: 324.0,
        attack: 0.028,
        detune: 0.0,
    },
}
