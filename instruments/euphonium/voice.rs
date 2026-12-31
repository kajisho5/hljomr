// EXP-EUP-002 · revised research parameters, not measured constants.
Setup {
    code: "EUP",
    midi: 48,
    gain: 0.147298,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 305, cup_hz: 396, opening: 525 },
        brightness: 1.32,
        breath: 0.022,
        formant: 510.0,
        attack: 0.019,
        detune: 0.0,
    },
}
