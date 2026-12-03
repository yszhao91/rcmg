//! 从两条对应边构造侧壁曲面，并识别可精确保留的平移曲面。

use alloc::vec;

use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, LoftEndCondition, SurfaceGeometry};

pub(super) fn side_surface(
    inner: &CurveGeometry,
    inner_range: (f32, f32),
    outer: &CurveGeometry,
    outer_range: (f32, f32),
    inner_reversed: bool,
    outer_reversed: bool,
    tolerance: f32,
) -> SurfaceGeometry {
    if inner_reversed == outer_reversed
        && near(inner_range.0, outer_range.0, tolerance)
        && near(inner_range.1, outer_range.1, tolerance)
        && let Some(direction) = translated_curve(inner, outer, tolerance)
        && direction.length() > tolerance
    {
        return SurfaceGeometry::CurveExtrusion {
            profile: inner.clone(),
            direction,
        };
    }
    SurfaceGeometry::CurveLoft {
        sections: vec![inner.clone(), outer.clone()],
        section_parameter_ranges: vec![
            oriented_range(inner_range, inner_reversed),
            oriented_range(outer_range, outer_reversed),
        ],
        section_parameters: vec![0.0, 1.0],
        closed: false,
        ruled: true,
        start_condition: LoftEndCondition::default(),
        end_condition: LoftEndCondition::default(),
    }
}

/// 只将具有相同原生参数化的精确平移曲线降为 CurveExtrusion。
fn translated_curve(
    inner: &CurveGeometry,
    outer: &CurveGeometry,
    tolerance: f32,
) -> Option<XYZ<f32>> {
    let direction = match (inner, outer) {
        (CurveGeometry::Line { start: a, end: b }, CurveGeometry::Line { start: c, end: d }) => {
            let direction = *c - *a;
            near_vec(*d - *b, direction, tolerance).then_some(direction)?
        }
        (CurveGeometry::Line { start, end }, CurveGeometry::Nurbs(curve)) => {
            let (curve_start, curve_end) = nurbs_line(curve, tolerance)?;
            let direction = curve_start - *start;
            near_vec(curve_end - *end, direction, tolerance).then_some(direction)?
        }
        (CurveGeometry::Nurbs(curve), CurveGeometry::Line { start, end }) => {
            let (curve_start, curve_end) = nurbs_line(curve, tolerance)?;
            let direction = *start - curve_start;
            near_vec(*end - curve_end, direction, tolerance).then_some(direction)?
        }
        (
            CurveGeometry::Arc {
                center: a,
                radius: ar,
                start_angle: as_,
                end_angle: ae,
            },
            CurveGeometry::Arc {
                center: b,
                radius: br,
                start_angle: bs,
                end_angle: be,
            },
        ) if near(*ar, *br, tolerance)
            && near(*as_, *bs, tolerance)
            && near(*ae, *be, tolerance) =>
        {
            *b - *a
        }
        (
            CurveGeometry::CircularArc {
                center: a,
                normal: an,
                reference_direction: ax,
                radius: ar,
                start_angle: as_,
                end_angle: ae,
            },
            CurveGeometry::CircularArc {
                center: b,
                normal: bn,
                reference_direction: bx,
                radius: br,
                start_angle: bs,
                end_angle: be,
            },
        ) if near_vec(*an, *bn, tolerance)
            && near_vec(*ax, *bx, tolerance)
            && near(*ar, *br, tolerance)
            && near(*as_, *bs, tolerance)
            && near(*ae, *be, tolerance) =>
        {
            *b - *a
        }
        (CurveGeometry::Nurbs(a), CurveGeometry::Nurbs(b))
            if a.degree() == b.degree()
                && same_scalars(a.knots(), b.knots(), tolerance)
                && same_scalars(a.weights(), b.weights(), tolerance)
                && a.control_points().len() == b.control_points().len() =>
        {
            let direction = *b.control_points().first()? - *a.control_points().first()?;
            a.control_points()
                .iter()
                .zip(b.control_points())
                .all(|(a, b)| near_vec(*b - *a, direction, tolerance))
                .then_some(direction)?
        }
        (
            CurveGeometry::LoftRail {
                section_points: a,
                closed: ac,
                smooth: asmooth,
            },
            CurveGeometry::LoftRail {
                section_points: b,
                closed: bc,
                smooth: bsmooth,
            },
        ) if ac == bc && asmooth == bsmooth && a.len() == b.len() => {
            let direction = *b.first()? - *a.first()?;
            a.iter()
                .zip(b)
                .all(|(a, b)| near_vec(*b - *a, direction, tolerance))
                .then_some(direction)?
        }
        _ => return None,
    };
    (direction.x.is_finite() && direction.y.is_finite() && direction.z.is_finite())
        .then_some(direction)
}

fn nurbs_line(curve: &rcmg_curve::NurbsCurve<f32>, tolerance: f32) -> Option<(XYZ<f32>, XYZ<f32>)> {
    if curve.degree() != 1
        || curve.control_points().len() != 2
        || !same_scalars(curve.weights(), &[1.0, 1.0], tolerance)
        || !same_scalars(curve.knots(), &[0.0, 0.0, 1.0, 1.0], tolerance)
    {
        return None;
    }
    Some((curve.control_points()[0], curve.control_points()[1]))
}

fn same_scalars(first: &[f32], second: &[f32], tolerance: f32) -> bool {
    first.len() == second.len()
        && first
            .iter()
            .zip(second)
            .all(|(first, second)| near(*first, *second, tolerance))
}

fn near(first: f32, second: f32, tolerance: f32) -> bool {
    (first - second).abs() <= tolerance
}

fn near_vec(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    (first - second).length() <= tolerance
}

fn oriented_range(range: (f32, f32), reversed: bool) -> (f32, f32) {
    if reversed { (range.1, range.0) } else { range }
}
