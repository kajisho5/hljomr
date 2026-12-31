// EXP-PTP-002 · revised research parameters, not measured constants.
Setup {
    code: "PTP",
    midi: 79,
    gain: 0.085133,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 100, cup_hz: 1470, opening: 175 },
        brightness: 2.42,
        breath: 0.012,
        formant: 2790.0,
        attack: 0.007,
        detune: 0.0,
    },
}
