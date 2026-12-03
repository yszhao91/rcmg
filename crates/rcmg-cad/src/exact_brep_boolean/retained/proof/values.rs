//! 整行复制资格的逐位字段对照；未知曲线型保守不签证，不推断几何等价。
use super::*;
fn bits<const N: usize>(a: [f32; N], b: [f32; N]) -> bool {
    a.map(f32::to_bits) == b.map(f32::to_bits)
}
pub(super) fn xyz(a: XYZ<f32>, b: XYZ<f32>) -> bool {
    bits([a.x, a.y, a.z], [b.x, b.y, b.z])
}
pub(super) fn range(a: (f32, f32), b: (f32, f32)) -> bool {
    bits([a.0, a.1], [b.0, b.1])
}
pub(super) fn curve(a: &CurveGeometry, b: &CurveGeometry) -> bool {
    use CurveGeometry::*;
    match (a, b) {
        (Line { start: a, end: b }, Line { start: c, end: d }) => xyz(*a, *c) && xyz(*b, *d),
        (
            Arc {
                center: a,
                radius: r,
                start_angle: s,
                end_angle: e,
            },
            Arc {
                center: b,
                radius: q,
                start_angle: t,
                end_angle: f,
            },
        ) => xyz(*a, *b) && bits([*r, *s, *e], [*q, *t, *f]),
        (
            CircularArc {
                center: a,
                normal: n,
                reference_direction: x,
                radius: r,
                start_angle: s,
                end_angle: e,
            },
            CircularArc {
                center: b,
                normal: m,
                reference_direction: y,
                radius: q,
                start_angle: t,
                end_angle: f,
            },
        ) => xyz(*a, *b) && xyz(*n, *m) && xyz(*x, *y) && bits([*r, *s, *e], [*q, *t, *f]),
        _ => false,
    }
}
pub(super) fn pcurve(a: &ParametricCurve2D, b: &ParametricCurve2D) -> bool {
    use ParametricCurve2D::*;
    match (a, b) {
        (
            Line {
                origin: a,
                direction: b,
            },
            Line {
                origin: c,
                direction: d,
            },
        ) => bits(*a, *c) && bits(*b, *d),
        (
            CircularArc {
                center: a,
                radius: r,
            },
            CircularArc {
                center: b,
                radius: s,
            },
        ) => bits(*a, *b) && r.to_bits() == s.to_bits(),
        (
            EllipseArc {
                center: a,
                axis_u: b,
                axis_v: c,
            },
            EllipseArc {
                center: d,
                axis_u: e,
                axis_v: f,
            },
        ) => bits(*a, *d) && bits(*b, *e) && bits(*c, *f),
        _ => false,
    }
}
