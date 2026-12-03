//! 圆弧支撑坐标系中的周期参数展开与有界区间求交。

use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, evaluate_curve};

const SAMPLE_COUNT: usize = 16;

pub(super) fn curve_angular_range(
    arc: &CurveGeometry,
    curve: &CurveGeometry,
    range: (f32, f32),
) -> Option<(f32, f32)> {
    let mut previous = None;
    let mut first = 0.0_f32;
    let mut direction = 0.0_f32;
    for index in 0..=SAMPLE_COUNT {
        let fraction = index as f32 / SAMPLE_COUNT as f32;
        let parameter = range.0 + (range.1 - range.0) * fraction;
        let raw = arc_parameter(arc, evaluate_curve(curve, parameter))?;
        let angle = previous.map_or(raw, |value| lift_near(raw, value));
        if index == 0 {
            first = angle;
        } else {
            let delta = angle - previous?;
            if delta.abs() > f32::EPSILON {
                if direction != 0.0 && delta.signum() != direction.signum() {
                    return None;
                }
                direction = delta;
            }
        }
        previous = Some(angle);
    }
    let end = previous?;
    (direction != 0.0 && first.to_bits() != end.to_bits()).then_some((first, end))
}

pub(super) fn directed_overlap(first: (f32, f32), second: (f32, f32)) -> Option<(f32, f32)> {
    let first_low = first.0.min(first.1);
    let first_high = first.0.max(first.1);
    let first_middle = (first.0 + first.1) * 0.5;
    let second_middle = (second.0 + second.1) * 0.5;
    let center_shift = ((first_middle - second_middle) / core::f32::consts::TAU).round();
    let mut best = None;
    for offset in -2..=2 {
        let shift = (center_shift + offset as f32) * core::f32::consts::TAU;
        let shifted = (second.0 + shift, second.1 + shift);
        let low = first_low.max(shifted.0.min(shifted.1));
        let high = first_high.min(shifted.0.max(shifted.1));
        if high <= low {
            continue;
        }
        let overlap = if first.1 > first.0 {
            (low, high)
        } else {
            (high, low)
        };
        let length = high - low;
        if best
            .as_ref()
            .is_none_or(|(_, best_length)| length > *best_length)
        {
            best = Some((overlap, length));
        }
    }
    best.map(|(overlap, _)| overlap)
}

fn arc_parameter(arc: &CurveGeometry, point: XYZ<f32>) -> Option<f32> {
    let CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        ..
    } = arc
    else {
        return None;
    };
    let x = normalized(*reference_direction)?;
    let y = normalized(normalized(*normal)?.cross(x))?;
    let radial = point - *center;
    Some(radial.dot(y).atan2(radial.dot(x)))
}

fn lift_near(value: f32, reference: f32) -> f32 {
    value + ((reference - value) / core::f32::consts::TAU).round() * core::f32::consts::TAU
}

fn normalized(vector: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = vector.length();
    (length.is_finite() && length > f32::EPSILON).then_some(vector / length)
}
