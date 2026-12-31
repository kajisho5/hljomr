// EXP-HRN-002 · revised research parameters, not measured constants.
Setup {
    code: "HRN",
    midi: 55,
    gain: 0.155881,
    model: Model::Pipe {
        driver: Driver::Lip { cup_hz: 415, opening: 340 },
        brightness: 1.04,
        breath: 0.028,
        formant: 570.0,
        attack: 0.025,
        detune: 0.0,
    },
}
