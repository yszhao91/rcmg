//! 线性集合的候选参数与原f32点残差验证；不是精确交点或无根证书。
use super::*;
/// 给原f32点选择原两点参数，并以向外区间复验线性重建误差≤正有限长度容差。
/// 原生参数相对原两点，支持线段/射线/整线；None表示该存储候选不合格，
/// 不能据此证明曲线与线不相交。域在参数存储上严格判断，不加入域epsilon。
pub fn project_point_parameter_f32(
    point: [f32; 2],
    line: [[f32; 2]; 2],
    domain: LineParameterDomain,
    tolerance: f32,
) -> Result<Option<f32>, LineIncidenceError> {
    if point
        .into_iter()
        .chain(line.into_iter().flatten())
        .any(|v| !v.is_finite())
        || line[0] == line[1]
        || !tolerance.is_finite()
        || tolerance <= 0.
    {
        return Err(LineIncidenceError::InvalidInput);
    }
    let direction = delta(line[0], line[1]);
    let relative = delta(line[0], point);
    let dot = |a: [Interval64; 2], b: [Interval64; 2]| a[0] * b[0] + a[1] * b[1];
    let interval = dot(relative, direction)
        .div_outward(dot(direction, direction))
        .map_err(|_| LineIncidenceError::Uncertain)?;
    let t = interval.lower().midpoint(interval.upper()) as f32;
    if !t.is_finite()
        || match domain {
            LineParameterDomain::Segment => !(0. ..=1.).contains(&t),
            LineParameterDomain::Ray => t < 0.,
            LineParameterDomain::Infinite => false,
        }
    {
        return Ok(None);
    }
    let value = eval(line, scalar(t));
    let mut square = scalar(0.);
    for axis in 0..2 {
        let d = value[axis] - scalar(point[axis]);
        square = square + d * d;
    }
    Ok((square.upper() <= f64::from(tolerance) * f64::from(tolerance)).then_some(t))
}
