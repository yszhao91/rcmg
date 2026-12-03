//! 原Frame的获证仿射构造/比较；不先把原native乘加舍入到f32再判断空间关系。
use super::{PlaneFrameRelationError as Error, same_oriented_plane_support_f32};
use rcmg_core::XYZ;
use rcmg_scalar::{Expansion64 as E, Interval64 as I};

/// 原f32 Frame/UV定义的真实坐标区间；axes量纲为源长度/native单位，不改原坐标。
pub fn frame_point_interval_f32(frame: [XYZ<f32>; 3], uv: [f32; 2]) -> Result<[I; 3], Error> {
    validate(frame, uv)?;
    let [o, u, v] = frame.map(xyz);
    let coordinate =
        |i: usize| scalar(o[i]) + scalar(u[i]) * scalar(uv[0]) + scalar(v[i]) * scalar(uv[1]);
    Ok([coordinate(0), coordinate(1), coordinate(2)])
}
/// 原native表达式是否恰等于给定f32点；不用RN相等冒充真实空间直段。
pub fn frame_point_matches_f32(
    frame: [XYZ<f32>; 3],
    uv: [f32; 2],
    point: XYZ<f32>,
) -> Result<bool, Error> {
    validate(frame, uv)?;
    if xyz(point).into_iter().any(|x| !x.is_finite()) {
        return Err(Error::NonFinite);
    }
    let [o, u, v] = frame.map(xyz);
    let p = xyz(point);
    // 二次f32差积指数[-298,259]在原Expansion正常数域，含Splitter也不溢出。
    Ok((0..3).all(|i| {
        exact(o[i])
            .add(&exact(u[i]).mul(&exact(uv[0])))
            .add(&exact(v[i]).mul(&exact(uv[1])))
            .sub(&exact(p[i]))
            .sign()
            == 0
    }))
}
/// 原point=origin+direction*t是否恰在Plane；不把构造出的RN点替代原乘积。
/// 有限f32最高四次行列式界保守[-596,520]，连Splitter仍在原f64安全域。
pub fn affine_point_on_plane_support_f32(
    frame: [XYZ<f32>; 3],
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    t: f32,
) -> Result<bool, Error> {
    validate(frame, [t, 0.])?;
    if xyz(origin)
        .into_iter()
        .chain(xyz(direction))
        .any(|x| !x.is_finite())
    {
        return Err(Error::NonFinite);
    }
    let [o, u, v] = frame.map(|p| xyz(p).map(f64::from));
    let det = |p: [f64; 3]| super::det(&[u.to_vec(), v.to_vec(), p.to_vec()]);
    Ok(det(xyz(origin).map(f64::from))
        .sub(&det(o))
        .add(&det(xyz(direction).map(f64::from)).mul(&exact(t)))
        .sign()
        == 0)
}
fn validate(frame: [XYZ<f32>; 3], uv: [f32; 2]) -> Result<(), Error> {
    if uv.into_iter().any(|v| !v.is_finite()) {
        return Err(Error::NonFinite);
    }
    same_oriented_plane_support_f32(frame, frame).map(|_| ())
}
fn scalar(x: f32) -> I {
    I::point(f64::from(x)).expect("已核有限f32")
}
fn exact(x: f32) -> E {
    E::scalar(f64::from(x))
}
fn xyz(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
#[cfg(test)]
mod tests;
