//! Trusted, little-endian files from EXP-PNO-04.
use super::Piano;
pub struct Fixture {
    rows: Vec<[f64; 5]>,
    params: [f64; 33],
    pub frames: usize,
}
impl Fixture {
    pub fn parse(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() < 16 {
            return Err("missing header");
        }
        let u = |i| u32::from_le_bytes(bytes[i..i + 4].try_into().unwrap());
        let n = u(8) as usize;
        if u(0) != 48000
            || u(4) != 40800
            || !(2..=8).contains(&n)
            || u(12) != 4
            || bytes.len() != 16 + 8 * (5 * n + 33)
        {
            return Err("invalid layout");
        }
        let mut fields = bytes[16..]
            .chunks_exact(8)
            .map(|c| f64::from_le_bytes(c.try_into().unwrap()));
        let rows: Vec<[f64; 5]> = (0..n)
            .map(|_| std::array::from_fn(|_| fields.next().unwrap()))
            .collect();
        let params: [f64; 33] = std::array::from_fn(|_| fields.next().unwrap());
        if !rows.iter().flatten().chain(&params).all(|v| v.is_finite())
            || !rows.iter().all(|r| (21.0..=88.0).contains(&r[0]))
            || [8, 15, 16, 17, 18, 19, 20, 21]
                .iter()
                .any(|&j| params[j] <= 0.)
        {
            return Err("invalid fixture");
        }
        Ok(Self {
            rows,
            params,
            frames: 40800,
        })
    }
    pub fn engine(&self) -> Piano {
        Piano::prepare(&self.rows, self.params, 48000, 4, None)
    }
}
