// EXP-WGT-002 · revised research parameters, not measured constants.
Setup {
    code: "WGT",
    midi: 51,
    gain: 0.145289,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 270, cup_hz: 485, opening: 660 },
        brightness: 1.18,
        breath: 0.026,
        formant: 558.0,
        attack: 0.03,
        detune: 0.0,
    },
}
