// EXP-ECL-001 · initial research parameters, not measured constants.
Setup {
    code: "ECL",
    midi: 74,
    gain: 0.209022,
    model: Model::Pipe {
        driver: Driver::Cylinder,
        brightness: 2.5,
        breath: 0.022,
        formant: 2330.0,
        attack: 0.011,
        detune: 0.0,
    },
}
