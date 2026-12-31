// EXP-TBN-002 · revised research parameters, not measured constants.
Setup {
    code: "TBN",
    midi: 53,
    gain: 0.112271,
    model: Model::Pipe {
        driver: Driver::Lip { hand: 0., bell_mm: 205, cup_hz: 630, opening: 240 },
        brightness: 1.94,
        breath: 0.027,
        formant: 855.0,
        attack: 0.013,
        detune: 0.0,
    },
}
