//! 有限网页输入的XYZ解析；只做预算/格式边界，不复制几何算法。
use serde_json::Value;

pub fn point(v: &Value) -> Result<[f64; 3], String> {
    let a = v
        .as_array()
        .filter(|a| a.len() == 3)
        .ok_or("Expected XYZ array")?;
    let mut out = [0.; 3];
    for (i, x) in a.iter().enumerate() {
        out[i] = x
            .as_f64()
            .filter(|x| x.is_finite() && x.abs() <= 1000.)
            .ok_or("Demo coordinates must be finite and within ±1000")?;
    }
    Ok(out)
}
pub fn points(v: &Value, key: &str, maximum: usize) -> Result<Vec<[f64; 3]>, String> {
    v[key]
        .as_array()
        .filter(|a| a.len() <= maximum)
        .ok_or("Demo point budget")?
        .iter()
        .map(point)
        .collect()
}
