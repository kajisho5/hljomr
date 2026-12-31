// EXP-SHO-001 · initial research parameters, not measured constants.
Setup {
    code: "SHO",
    midi: 72,
    gain: 0.423535,
    model: Model::Pipe {
        driver: Driver::Free,
        brightness: 1.24,
        breath: 0.022,
        formant: 2530.0,
        attack: 0.044,
        detune: 5.0,
    },
}
