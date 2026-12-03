//! 已有精确Frame关系证明同无限圆拉伸支撑；不拿Surface枚举或容差接近代替同域。
use rcmg_core::XYZ;
use rcmg_geometry::plane_frame_relation::same_oriented_plane_support_f32 as same;
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

/// 返回生成方向是否同向；不同半径/相位/轴/真折壁均不授予合域资格。
pub(super) fn same_support(a: &SurfaceGeometry, b: &SurfaceGeometry) -> Option<bool> {
    let (
        SurfaceGeometry::CurveExtrusion {
            profile:
                CurveGeometry::CircularArc {
                    center: ac,
                    normal: an,
                    reference_direction: ax,
                    radius: ar,
                    ..
                },
            direction: ad,
        },
        SurfaceGeometry::CurveExtrusion {
            profile:
                CurveGeometry::CircularArc {
                    center: bc,
                    normal: bn,
                    reference_direction: bx,
                    radius: br,
                    ..
                },
            direction: bd,
        },
    ) = (a, b)
    else {
        return None;
    };
    if an != bn || ax != bx || ar != br {
        return None;
    }
    let (x, y) = rcmg_topo::tessellation::try_circular_arc_axes(*an, *ax)?;
    // 两个非退化平面的交线就是原d轴：同中心线和生成方向均复用原exact Frame Owner。
    if !same([*ac, *ad, x], [*bc, *ad, x]).ok()? || !same([*ac, *ad, y], [*bc, *ad, y]).ok()? {
        return None;
    }
    let wide = |p: XYZ<f32>| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
    let forward = wide(*ad).dot(wide(*bd)) > 0.;
    let d = if forward { *bd } else { -*bd };
    if !same([XYZ::ZERO, *ad, x], [XYZ::ZERO, d, x]).ok()?
        || !same([XYZ::ZERO, *ad, y], [XYZ::ZERO, d, y]).ok()?
    {
        return None;
    }
    Some(forward)
}
#[cfg(test)]
mod tests;
