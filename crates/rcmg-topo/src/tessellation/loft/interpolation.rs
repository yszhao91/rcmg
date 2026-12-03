//! 原放样插值函数，保持数值表达式与次序。

use crate::{LoftContinuity, LoftEndCondition};
use rcmg_core::XYZ;

pub(in crate::tessellation) fn evaluate_rail(
    points: &[XYZ<f32>],
    closed: bool,
    smooth: bool,
    parameter: f32,
) -> XYZ<f32> {
    interpolate(points, closed, smooth, parameter)
}

pub(super) fn interpolate_conditioned(
    points: &[XYZ<f32>],
    parameters: &[f32],
    closed: bool,
    smooth: bool,
    start: LoftEndCondition,
    end: LoftEndCondition,
    parameter: f32,
) -> XYZ<f32> {
    if closed || !smooth || points.len() < 2 {
        return interpolate_parameterized(points, parameters, closed, smooth, parameter);
    }
    let (index, t) = locate_span(parameters, false, parameter);
    let spans = points.len() - 1;
    if index == 0 && start.continuity != LoftContinuity::G0 {
        return endpoint(
            points[0],
            points[1],
            estimate_derivative(points, 1),
            estimate_second(points, 1),
            start,
            t,
            true,
        );
    }
    if index + 1 == spans && end.continuity != LoftContinuity::G0 {
        return endpoint(
            points[index],
            points[index + 1],
            estimate_derivative(points, index),
            estimate_second(points, index),
            end,
            t,
            false,
        );
    }
    interpolate_parameterized(points, parameters, false, true, parameter)
}

fn endpoint(
    a: XYZ<f32>,
    b: XYZ<f32>,
    other_d: XYZ<f32>,
    other_dd: XYZ<f32>,
    condition: LoftEndCondition,
    t: f32,
    at_start: bool,
) -> XYZ<f32> {
    let length = (b - a).length();
    let constrained =
        normalized(condition.direction).unwrap_or(other_d) * length * condition.weight;
    if condition.continuity == LoftContinuity::G1 {
        if at_start {
            cubic(a, b, constrained, other_d, t)
        } else {
            cubic(a, b, other_d, constrained, t)
        }
    } else if at_start {
        quintic(
            a,
            b,
            constrained,
            other_d,
            XYZ::new(0.0, 0.0, 0.0),
            other_dd,
            t,
        )
    } else {
        quintic(
            a,
            b,
            other_d,
            constrained,
            other_dd,
            XYZ::new(0.0, 0.0, 0.0),
            t,
        )
    }
}

fn cubic(a: XYZ<f32>, b: XYZ<f32>, da: XYZ<f32>, db: XYZ<f32>, t: f32) -> XYZ<f32> {
    let t2 = t * t;
    let t3 = t2 * t;
    a * (2.0 * t3 - 3.0 * t2 + 1.0)
        + b * (-2.0 * t3 + 3.0 * t2)
        + da * (t3 - 2.0 * t2 + t)
        + db * (t3 - t2)
}

fn quintic(
    a: XYZ<f32>,
    b: XYZ<f32>,
    da: XYZ<f32>,
    db: XYZ<f32>,
    dda: XYZ<f32>,
    ddb: XYZ<f32>,
    t: f32,
) -> XYZ<f32> {
    let a2 = dda * 0.5;
    let c0 = b - a - da - a2;
    let c1 = db - da - a2 * 2.0;
    let c2 = ddb - a2 * 2.0;
    let a3 = c0 * 10.0 - c1 * 4.0 + c2 * 0.5;
    let a4 = c0 * -15.0 + c1 * 7.0 - c2;
    let a5 = c0 * 6.0 - c1 * 3.0 + c2 * 0.5;
    a + da * t + a2 * t * t + a3 * t.powi(3) + a4 * t.powi(4) + a5 * t.powi(5)
}

fn estimate_derivative(points: &[XYZ<f32>], index: usize) -> XYZ<f32> {
    if index == 0 {
        points[1] - points[0]
    } else if index + 1 >= points.len() {
        points[index] - points[index - 1]
    } else {
        (points[index + 1] - points[index - 1]) * 0.5
    }
}

fn estimate_second(points: &[XYZ<f32>], index: usize) -> XYZ<f32> {
    if index == 0 || index + 1 >= points.len() {
        XYZ::new(0.0, 0.0, 0.0)
    } else {
        points[index - 1] - points[index] * 2.0 + points[index + 1]
    }
}

pub(super) fn normalized(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let size = value.length();
    (size > 1.0e-12).then(|| value / size)
}

fn interpolate(points: &[XYZ<f32>], closed: bool, smooth: bool, parameter: f32) -> XYZ<f32> {
    if points.is_empty() {
        return XYZ::new(0.0, 0.0, 0.0);
    }
    if points.len() == 1 {
        return points[0];
    }
    let spans = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    let scaled = parameter.clamp(0.0, 1.0) * spans as f32;
    let index = (scaled.floor() as usize).min(spans.saturating_sub(1));
    let t = (scaled - index as f32).clamp(0.0, 1.0);
    let next = (index + 1) % points.len();
    if !smooth {
        return points[index] + (points[next] - points[index]) * t;
    }
    let previous = if index == 0 {
        if closed { points.len() - 1 } else { 0 }
    } else {
        index - 1
    };
    let after = if next + 1 < points.len() {
        next + 1
    } else if closed {
        (next + 1) % points.len()
    } else {
        points.len() - 1
    };
    catmull(
        points[previous],
        points[index],
        points[next],
        points[after],
        t,
    )
}

fn interpolate_parameterized(
    points: &[XYZ<f32>],
    parameters: &[f32],
    closed: bool,
    smooth: bool,
    parameter: f32,
) -> XYZ<f32> {
    if points.len() < 2 {
        return points.first().copied().unwrap_or(XYZ::new(0.0, 0.0, 0.0));
    }
    let (index, t) = locate_span(parameters, closed, parameter);
    let next = (index + 1) % points.len();
    if !smooth {
        return points[index] + (points[next] - points[index]) * t;
    }
    let previous = if index == 0 {
        if closed { points.len() - 1 } else { 0 }
    } else {
        index - 1
    };
    let after = if next + 1 < points.len() {
        next + 1
    } else if closed {
        (next + 1) % points.len()
    } else {
        points.len() - 1
    };
    catmull(
        points[previous],
        points[index],
        points[next],
        points[after],
        t,
    )
}

fn locate_span(parameters: &[f32], closed: bool, parameter: f32) -> (usize, f32) {
    let value = parameter.clamp(0.0, 1.0);
    if closed && value >= parameters[parameters.len() - 1] {
        let start = parameters[parameters.len() - 1];
        return (
            parameters.len() - 1,
            ((value - start) / (1.0 - start)).clamp(0.0, 1.0),
        );
    }
    let index = parameters
        .windows(2)
        .position(|pair| value <= pair[1])
        .unwrap_or(parameters.len() - 2);
    let start = parameters[index];
    let end = parameters[index + 1];
    (index, ((value - start) / (end - start)).clamp(0.0, 1.0))
}

fn catmull(a: XYZ<f32>, b: XYZ<f32>, c: XYZ<f32>, d: XYZ<f32>, t: f32) -> XYZ<f32> {
    let t2 = t * t;
    let t3 = t2 * t;
    (b * 2.0
        + (c - a) * t
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * t2
        + (-a + b * 3.0 - c * 3.0 + d) * t3)
        * 0.5
}
