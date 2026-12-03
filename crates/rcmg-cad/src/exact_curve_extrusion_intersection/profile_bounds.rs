//! 母线原表示到Curve保守界的数据适配；投影复用Scalar向外算术。
use rcmg_core::XYZ;
use rcmg_scalar::Interval64 as I;
use rcmg_topo::CurveGeometry;

pub(super) fn projected(
    profile: &CurveGeometry,
    axis: XYZ<f32>,
    range: (f32, f32),
) -> Option<(XYZ<f64>, XYZ<f64>)> {
    let source = source_bounds(profile, range)?;
    let low = [source.0.x, source.0.y, source.0.z];
    let high = [source.1.x, source.1.y, source.1.z];
    let point = [
        I::new(low[0], high[0]).ok()?,
        I::new(low[1], high[1]).ok()?,
        I::new(low[2], high[2]).ok()?,
    ];
    let axis = [
        I::point(f64::from(axis.x)).ok()?,
        I::point(f64::from(axis.y)).ok()?,
        I::point(f64::from(axis.z)).ok()?,
    ];
    let dot = point[0] * axis[0] + point[1] * axis[1] + point[2] * axis[2];
    let answer = [0, 1, 2].map(|i| point[i] - axis[i] * dot);
    if answer
        .iter()
        .any(|v| !v.lower().is_finite() || !v.upper().is_finite())
    {
        return None;
    }
    Some((
        XYZ::new(answer[0].lower(), answer[1].lower(), answer[2].lower()),
        XYZ::new(answer[0].upper(), answer[1].upper(), answer[2].upper()),
    ))
}

fn source_bounds(profile: &CurveGeometry, range: (f32, f32)) -> Option<(XYZ<f64>, XYZ<f64>)> {
    match profile {
        CurveGeometry::Line { start, end } => {
            rcmg_curve::bezier::interval_control_bounds(&[*start, *end], range)
        }
        CurveGeometry::Nurbs(curve) => rcmg_curve::nurbs::interval_evaluation_bounds(
            curve.control_points(),
            curve.weights(),
            curve.knots(),
            curve.degree(),
            range,
        ),
        CurveGeometry::Arc { center, radius, .. } => rcmg_curve::arc::frame_interval_bounds(
            widen(*center),
            [XYZ::X, XYZ::Y],
            [f64::from(*radius); 2],
            (f64::from(range.0), f64::from(range.1)),
        ),
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            ..
        } => {
            let (x, y) =
                rcmg_topo::tessellation::try_circular_arc_axes(*normal, *reference_direction)?;
            let domains = rcmg_topo::pcurve::periodic_parameter_intervals(range)?;
            let mut result = None;
            for domain in domains.into_iter().flatten() {
                let bounds = rcmg_curve::arc::frame_interval_bounds(
                    widen(*center),
                    [widen(x), widen(y)],
                    [f64::from(*radius); 2],
                    domain,
                )?;
                result = Some(match result {
                    None => bounds,
                    Some(previous) => hull(previous, bounds),
                });
            }
            result
        }
        CurveGeometry::SweepRail { .. } | CurveGeometry::LoftRail { .. } => None,
    }
}

fn widen(value: XYZ<f32>) -> XYZ<f64> {
    XYZ::new(f64::from(value.x), f64::from(value.y), f64::from(value.z))
}
fn hull(a: (XYZ<f64>, XYZ<f64>), b: (XYZ<f64>, XYZ<f64>)) -> (XYZ<f64>, XYZ<f64>) {
    (
        XYZ::new(a.0.x.min(b.0.x), a.0.y.min(b.0.y), a.0.z.min(b.0.z)),
        XYZ::new(a.1.x.max(b.1.x), a.1.y.max(b.1.y), a.1.z.max(b.1.z)),
    )
}
