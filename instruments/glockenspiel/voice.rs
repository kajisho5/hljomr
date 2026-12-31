// EXP-GLK-001 · initial research parameters, not measured constants.
Setup {
    code: "GLK",
    midi: 84,
    gain: 0.131682,
    model: Model::Strike {
        material: Material::Metal,
        decay: 1.88,
        contact_ms: 0.084,
        sweep: 0.0,
        rattle: 0.0,
        ratios: &[1.0, 2.759, 5.406, 8.941, 13.45],
    },
}
