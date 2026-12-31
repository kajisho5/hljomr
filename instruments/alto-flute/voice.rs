// EXP-AFL-001 · initial research parameters, not measured constants.
Setup {
    code: "AFL",
    midi: 62,
    gain: 0.35437,
    model: Model::Pipe {
        driver: Driver::Jet,
        brightness: 0.98,
        breath: 0.115,
        formant: 1160.0,
        attack: 0.025,
        detune: 0.0,
    },
}
