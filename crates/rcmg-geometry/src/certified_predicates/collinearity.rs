//! 三维共线判定复用原认证二维方向谓词；不把普通叉积的数值零当作拓扑退化。
use super::{PredicateError, PredicateSign, orient2d_sign};
use rcmg_core::XYZ;

/// 认证三个三维米制点是否共线；重复点按共线处理，不是有效三角面的判定。
///
/// 坐标沿用原`XYZ<f64>`，全部有限f32精确扩为f64的输入均在原谓词域内。
/// 任一投影认证非零即可否定共线；只有三个投影均认证为零才返回true。
/// 尚不能认证且没有非零证明时保留原数值域错误，不以退化或有效代替未知。
pub fn collinear3d_checked(points_m: [XYZ<f64>; 3]) -> Result<bool, PredicateError> {
    let points = points_m.map(|p| [p.x, p.y, p.z]);
    if points.iter().flatten().any(|value| !value.is_finite()) {
        return Err(PredicateError::NonFiniteInput);
    }
    let mut unresolved = None;
    for (x, y) in [(0, 1), (0, 2), (1, 2)] {
        let [a, b, c] = points.map(|point| [point[x], point[y]]);
        match orient2d_sign(a, b, c) {
            Ok(result) if result.sign != PredicateSign::Zero => return Ok(false),
            Ok(_) => {}
            Err(error) => unresolved = Some(error),
        }
    }
    unresolved.map_or(Ok(true), Err)
}
