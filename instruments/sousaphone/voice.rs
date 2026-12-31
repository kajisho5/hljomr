// EXP-SUS-002 · revised research parameters, not measured constants.
Setup {
    code: "SUS",
    midi: 38,
    gain: 0.155748,
    model: Model::Pipe {
        driver: Driver::Lip { cup_hz: 360, opening: 360 },
        brightness: 1.57,
        breath: 0.038,
        formant: 448.0,
        attack: 0.024,
        detune: 0.0,
    },
}
