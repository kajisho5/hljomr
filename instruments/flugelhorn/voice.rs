// EXP-FLH-002 · revised research parameters, not measured constants.
Setup {
    code: "FLH",
    midi: 62,
    gain: 0.135518,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 158, cup_hz: 645, opening: 640 },
        brightness: 1.15,
        breath: 0.02,
        formant: 810.0,
        attack: 0.016,
        detune: 0.0,
    },
}
