// EXP-TPT-002 · revised research parameters, not measured constants.
Setup {
    code: "TPT",
    midi: 67,
    gain: 0.098303,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 122, cup_hz: 1040, opening: 250 },
        brightness: 2.1,
        breath: 0.014,
        formant: 1580.0,
        attack: 0.009,
        detune: 0.0,
    },
}
