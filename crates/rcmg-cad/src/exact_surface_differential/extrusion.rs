//! 解析母线拉伸的一阶导数；复用原圆坐标架，计算前提升，避免位置差分噪声。
use super::{ExactSurfaceDifferentialError as Error, XYZ};
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

type Derivatives = (XYZ<f64>, XYZ<f64>);

pub(super) fn derivatives(
    surface: &SurfaceGeometry,
    uv: [f64; 2],
) -> Result<Option<Derivatives>, Error> {
    let SurfaceGeometry::CurveExtrusion { profile, direction } = surface else {
        return Ok(None);
    };
    if !uv.into_iter().all(f64::is_finite) {
        return Err(Error::InvalidInput);
    }
    let circular = |center: XYZ<f32>, x: XYZ<f32>, y: XYZ<f32>, radius: f32| {
        if !finite(promote(center)) || !radius.is_finite() || radius <= 0. {
            return Err(Error::Evaluation);
        }
        let (sine, cosine) = uv[0].sin_cos();
        Ok(promote(x) * (-f64::from(radius) * sine) + promote(y) * (f64::from(radius) * cosine))
    };
    let du = match profile {
        CurveGeometry::Line { start, end } => promote(*end) - promote(*start),
        CurveGeometry::Arc { center, radius, .. } => {
            circular(*center, XYZ::new(1., 0., 0.), XYZ::new(0., 1., 0.), *radius)?
        }
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            ..
        } => {
            let (x, y) =
                rcmg_topo::tessellation::try_circular_arc_axes(*normal, *reference_direction)
                    .ok_or(Error::SingularFrame)?;
            circular(*center, x, y, *radius)?
        }
        _ => return Ok(None),
    };
    let dv = promote(*direction);
    if !finite(du) || !finite(dv) {
        return Err(Error::Evaluation);
    }
    Ok(Some((du, dv)))
}

pub(super) fn promote(value: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(value.x), f64::from(value.y), f64::from(value.z))
}

fn finite(value: XYZ<f64>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

/// 面积积分沿同一解析导数Owner取f64度量；不从量化后的world位置相减。
pub(crate) fn area_scale(surface: &SurfaceGeometry, uv: [f64; 2]) -> Result<f64, Error> {
    let narrow = uv.map(|n| n as f32);
    // 仍执行原位置有限性合同；解析切向不能掩盖无效支撑或world求值溢出。
    super::evaluate_surface_point(surface, narrow)?;
    if let Some((du, dv)) = derivatives(surface, uv)? {
        let length = du.cross(dv).length();
        return (length.is_finite()
            && length
                > f64::from(super::ExactSurfaceDifferentialOptions::default().singular_tolerance))
        .then_some(length)
        .ok_or(Error::SingularFrame);
    }
    let frame = super::evaluate_surface_differential(
        surface,
        narrow,
        super::ExactSurfaceDifferentialOptions::default(),
    )?;
    Ok(f64::from(
        frame.derivative_u.cross(frame.derivative_v).length(),
    ))
}
