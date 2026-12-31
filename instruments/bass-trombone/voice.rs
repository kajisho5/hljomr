// EXP-BTB-002 · revised research parameters, not measured constants.
Setup {
    code: "BTB",
    midi: 46,
    gain: 0.110154,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 254, cup_hz: 462, opening: 230 },
        brightness: 2.12,
        breath: 0.029,
        formant: 640.0,
        attack: 0.017,
        detune: 0.0,
    },
}
