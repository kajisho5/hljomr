// EXP-TMB-001 · initial research parameters, not measured constants.
Setup {
    code: "TMB",
    midi: 61,
    gain: 0.15019,
    model: Model::Strike {
        material: Material::Membrane,
        decay: 0.31,
        contact_ms: 0.152,
        sweep: 0.08,
        rattle: 1.22,
        ratios: &[1.0, 1.6, 2.4, 7.7, 10.4, 13.53, 17.29, 21.5],
    },
}
