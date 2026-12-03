//! 圆弧与原生Plane投影的整支撑系数证书；不以三个采样点替代全圆关系。
use super::super::DirectBodySourceError as Error;
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};
use rcmg_scalar::Interval64 as I;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{CurveGeometry, ParametricCurve2D};

/// 认证存储系数表示的整圆数学支撑；实际f32求值端点仍由调用者单独验证。
/// sin/cos共享参数且各在[-1,1]，残差按三个谐波系数的保守盒包含；
/// 不认证三角函数误差/全部中间f32求值误差，也不使用额外世界epsilon。
pub(super) fn certify(
    curve: &CurveGeometry,
    plane: PlaneSurface<f32>,
    projected: &ParametricCurve2D,
    tolerance: f32,
) -> Result<(), Error> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        ..
    } = curve
    else {
        return Err(Error::UnsupportedGeometry("整圆系数证书只接受CircularArc"));
    };
    let ParametricCurve2D::EllipseArc {
        center: uv,
        axis_u,
        axis_v,
    } = projected
    else {
        return Err(Error::UnsupportedGeometry("整圆投影必须是原EllipseArc"));
    };
    let (x, y) = rcmg_topo::tessellation::try_circular_arc_axes(*normal, *reference_direction)
        .ok_or(Error::InvalidTopology("圆支撑坐标架未获准入"))?;
    let c = coords(*center);
    let x = coords(x);
    let y = coords(y);
    let origin = coords(plane.origin);
    let u = coords(plane.u_axis);
    let v = coords(plane.v_axis);
    let signed = I::new(-1., 1.).expect("固定有限区间");
    let mut bound = [0.; 3];
    for at in 0..3 {
        let constant = point(c[at])?
            - (point(origin[at])? + point(u[at])? * point(uv[0])? + point(v[at])? * point(uv[1])?);
        let cosine = point(x[at])? * point(*radius)?
            - (point(u[at])? * point(axis_u[0])? + point(v[at])? * point(axis_u[1])?);
        let sine = point(y[at])? * point(*radius)?
            - (point(u[at])? * point(axis_v[0])? + point(v[at])? * point(axis_v[1])?);
        let residual = constant + cosine * signed + sine * signed;
        let upper = residual.lower().abs().max(residual.upper().abs());
        let value = upper as f32;
        bound[at] = if f64::from(value) < upper {
            value.next_up()
        } else {
            value
        };
    }
    // 盒中最大欧氏范数在各轴绝对上界处；距离算术只走原公共Owner。
    match classify_point_distance_f32(XYZ::new(bound[0], bound[1], bound[2]), XYZ::ZERO, tolerance)
    {
        Ok(PointDistanceRelation::Within) => Ok(()),
        _ => Err(Error::UnsupportedGeometry(
            "圆弧与Plane的整支撑残差未获Within证书",
        )),
    }
}
fn coords(p: XYZ<f32>) -> [f32; 3] {
    [p.x, p.y, p.z]
}
fn point(value: f32) -> Result<I, Error> {
    I::point(f64::from(value)).map_err(|_| Error::InvalidTopology("投影系数不是有限数"))
}

#[cfg(test)]
mod tests;
