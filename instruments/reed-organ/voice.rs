// EXP-ROR-001 · initial research parameters, not measured constants.
Setup {
    code: "ROR",
    midi: 60,
    gain: 0.256145,
    model: Model::Pipe {
        driver: Driver::Free,
        brightness: 0.91,
        breath: 0.018,
        formant: 830.0,
        attack: 0.042,
        detune: 2.0,
    },
}
