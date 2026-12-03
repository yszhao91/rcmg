//! 只校验示例作者输入；闭环、相交、分割和成面交给原直接几何Owner。
use serde_json::Value;
pub(super) fn strokes(value: &Value) -> Result<Vec<[[f32; 2]; 2]>, String> {
    let rows = value
        .as_array()
        .filter(|r| !r.is_empty() && r.len() <= 32)
        .ok_or("strokes_m requires 1..32 endpoint pairs")?;
    rows.iter()
        .map(|row| {
            let pair = row
                .as_array()
                .filter(|r| r.len() == 2)
                .ok_or("Stroke requires two endpoints")?;
            Ok([coordinates(&pair[0])?, coordinates(&pair[1])?])
        })
        .collect()
}
pub(super) fn coordinates<const N: usize>(value: &Value) -> Result<[f32; N], String> {
    let p = value
        .as_array()
        .filter(|r| r.len() == N)
        .ok_or("Coordinate dimension differs")?;
    let mut result = [0.; N];
    for (i, x) in p.iter().enumerate() {
        result[i] = x
            .as_f64()
            .filter(|x| x.is_finite() && x.abs() <= 32.)
            .ok_or("Finite input magnitude must be <=32; units follow the field contract")?
            as f32;
    }
    Ok(result)
}
