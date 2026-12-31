// EXP-COR-002 · revised research parameters, not measured constants.
Setup {
    code: "COR",
    midi: 65,
    gain: 0.116142,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 120, cup_hz: 800, opening: 495 },
        brightness: 1.61,
        breath: 0.018,
        formant: 1220.0,
        attack: 0.012,
        detune: 0.0,
    },
}
