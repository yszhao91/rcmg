//! 原优化变量展开/回写；不改变顺序或固定元数据。
use super::CurveSolverState;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_curve::ParametricCurve;

pub(super) fn to_params(curve: &ParametricCurve) -> Vec<f32> {
    let mut out = Vec::with_capacity(curve.dof_count());
    match curve {
        ParametricCurve::Line { start, end } => push_points(&mut out, &[*start, *end]),
        ParametricCurve::Circle { center, rim, .. } => push_points(&mut out, &[*center, *rim]),
        ParametricCurve::CircularArc {
            center, start, end, ..
        }
        | ParametricCurve::RationalQuadratic {
            start: center,
            control: start,
            end,
            ..
        } => push_three(&mut out, [*center, *start, *end]),
        ParametricCurve::Parabola {
            vertex,
            axis,
            lateral,
            min_parameter,
            max_parameter,
        } => {
            push_three(&mut out, [*vertex, *axis, *lateral]);
            out.extend([*min_parameter, *max_parameter]);
        }
        ParametricCurve::Hyperbola {
            center,
            major,
            minor,
            min_parameter,
            max_parameter,
            ..
        } => {
            push_three(&mut out, [*center, *major, *minor]);
            out.extend([*min_parameter, *max_parameter]);
        }
        ParametricCurve::Ellipse {
            center,
            major,
            minor,
        } => push_three(&mut out, [*center, *major, *minor]),
        ParametricCurve::EllipticArc {
            center,
            major,
            minor,
            start_angle,
            end_angle,
            ..
        } => {
            push_three(&mut out, [*center, *major, *minor]);
            out.extend([*start_angle, *end_angle]);
        }
        ParametricCurve::Bezier { control_points }
        | ParametricCurve::BSpline { control_points, .. } => push_points(&mut out, control_points),
    }
    out
}

pub(super) fn from_params<T: Clone>(curve: &mut ParametricCurve<T>, values: &[T]) {
    match curve {
        ParametricCurve::Line { start, end }
        | ParametricCurve::Circle {
            center: start,
            rim: end,
            ..
        } => {
            *start = xyz(values, 0);
            *end = xyz(values, 3);
        }
        ParametricCurve::CircularArc {
            center, start, end, ..
        }
        | ParametricCurve::RationalQuadratic {
            start: center,
            control: start,
            end,
            ..
        } => set_three(values, center, start, end),
        ParametricCurve::Parabola {
            vertex,
            axis,
            lateral,
            min_parameter,
            max_parameter,
        } => {
            set_three(values, vertex, axis, lateral);
            *min_parameter = values[9].clone();
            *max_parameter = values[10].clone();
        }
        ParametricCurve::Hyperbola {
            center,
            major,
            minor,
            min_parameter,
            max_parameter,
            ..
        } => {
            set_three(values, center, major, minor);
            *min_parameter = values[9].clone();
            *max_parameter = values[10].clone();
        }
        ParametricCurve::Ellipse {
            center,
            major,
            minor,
        } => set_three(values, center, major, minor),
        ParametricCurve::EllipticArc {
            center,
            major,
            minor,
            start_angle,
            end_angle,
            ..
        } => {
            set_three(values, center, major, minor);
            *start_angle = values[9].clone();
            *end_angle = values[10].clone();
        }
        ParametricCurve::Bezier { control_points }
        | ParametricCurve::BSpline { control_points, .. } => set_points(values, control_points),
    }
}

fn push_points(out: &mut Vec<f32>, points: &[XYZ<f32>]) {
    for p in points {
        out.extend([p.x, p.y, p.z]);
    }
}
fn push_three(out: &mut Vec<f32>, points: [XYZ<f32>; 3]) {
    push_points(out, &points);
}
fn set_points<T: Clone>(values: &[T], points: &mut [XYZ<T>]) {
    for (i, p) in points.iter_mut().enumerate() {
        *p = xyz(values, i * 3);
    }
}
fn set_three<T: Clone>(values: &[T], a: &mut XYZ<T>, b: &mut XYZ<T>, c: &mut XYZ<T>) {
    *a = xyz(values, 0);
    *b = xyz(values, 3);
    *c = xyz(values, 6);
}
fn xyz<T: Clone>(values: &[T], offset: usize) -> XYZ<T> {
    XYZ::new(
        values[offset].clone(),
        values[offset + 1].clone(),
        values[offset + 2].clone(),
    )
}
