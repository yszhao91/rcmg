//! 固定坐标架圆/椭圆的保守角区间界；三角范围只调用Scalar唯一向外内核。
use rcmg_core::XYZ;
use rcmg_scalar::Interval64 as I;

/// 包围 `center + axes[0]*radii[0]*cos(t) + axes[1]*radii[1]*sin(t)`。
/// 输入角度为弧度；两条轴是原作者固定坐标架，不在这里重新归一化。
/// 返回数学曲线的向外界，不认证外部libm的求值误差；超出三角证书预算返回None。
pub fn frame_interval_bounds(
    center: XYZ<f64>,
    axes: [XYZ<f64>; 2],
    radii: [f64; 2],
    angles: (f64, f64),
) -> Option<(XYZ<f64>, XYZ<f64>)> {
    if [
        angles.0, angles.1, center.x, center.y, center.z, radii[0], radii[1], axes[0].x, axes[0].y,
        axes[0].z, axes[1].x, axes[1].y, axes[1].z,
    ]
    .into_iter()
    .any(|value| !value.is_finite())
    {
        return None;
    }
    let angle = I::new(angles.0.min(angles.1), angles.0.max(angles.1)).ok()?;
    let (sine, cosine) = angle.sin_cos_outward()?;
    let x = I::point(radii[0]).ok()? * cosine;
    let y = I::point(radii[1]).ok()? * sine;
    let c = [center.x, center.y, center.z];
    let u = [axes[0].x, axes[0].y, axes[0].z];
    let v = [axes[1].x, axes[1].y, axes[1].z];
    let coordinate =
        |i| Some(I::point(c[i]).ok()? + I::point(u[i]).ok()? * x + I::point(v[i]).ok()? * y);
    let values = [coordinate(0)?, coordinate(1)?, coordinate(2)?];
    if values
        .iter()
        .any(|v| !v.lower().is_finite() || !v.upper().is_finite())
    {
        return None;
    }
    Some((
        XYZ::new(values[0].lower(), values[1].lower(), values[2].lower()),
        XYZ::new(values[0].upper(), values[1].upper(), values[2].upper()),
    ))
}
