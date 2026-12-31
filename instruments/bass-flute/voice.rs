// EXP-BFL-001 · initial research parameters, not measured constants.
Setup {
    code: "BFL",
    midi: 55,
    gain: 0.329245,
    model: Model::Pipe {
        driver: Driver::Jet,
        brightness: 1.15,
        breath: 0.17,
        formant: 785.0,
        attack: 0.035,
        detune: 0.0,
    },
}
