// EXP-EPN-001 · initial research parameters, not measured constants.
Setup {
    code: "EPN",
    midi: 60,
    gain: 0.105471,
    model: Model::Strike {
        material: Material::Tine,
        decay: 1.94,
        contact_ms: 0.43,
        sweep: 0.0,
        rattle: 0.0,
        ratios: &[1.0, 1.003, 2.006, 5.38, 11.2, 17.9],
    },
}
