//! 从已识别孔特征发现等距直线阵列和等角圆周阵列。

extern crate alloc;

use alloc::{vec, vec::Vec};
use core::f32::consts::TAU;
use rcmg_core::XYZ;

use crate::exact_hole_recognition::RecognizedHoleFeature;

/// 已识别孔阵列类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HolePatternKind {
    /// 等距直线阵列。
    Linear,
    /// 等角圆周阵列。
    Circular,
}

/// 一组孔的空间阵列规律。
#[derive(Debug, Clone, PartialEq)]
pub struct RecognizedHolePattern {
    /// 阵列类型。
    pub kind: HolePatternKind,
    /// 对应输入孔数组中的索引。
    pub hole_indices: Vec<usize>,
    /// 直线阵列方向。
    pub direction: Option<XYZ<f32>>,
    /// 直线阵列间距。
    pub spacing: Option<f32>,
    /// 圆周阵列中心。
    pub center: Option<XYZ<f32>>,
    /// 圆周阵列半径。
    pub pattern_radius: Option<f32>,
    /// 圆周阵列角间距。
    pub angle_spacing: Option<f32>,
}

/// 发现具有相同孔定义的三实例以上阵列。
pub fn recognize_hole_patterns(
    holes: &[RecognizedHoleFeature],
    tolerance: f32,
) -> Vec<RecognizedHolePattern> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Vec::new();
    }
    let mut visited = vec![false; holes.len()];
    let mut result = Vec::new();
    for seed in 0..holes.len() {
        if visited[seed] {
            continue;
        }
        let group = (seed..holes.len())
            .filter(|index| !visited[*index] && compatible(&holes[seed], &holes[*index], tolerance))
            .collect::<Vec<_>>();
        for index in &group {
            visited[*index] = true;
        }
        if group.len() < 3 {
            continue;
        }
        let points = group
            .iter()
            .map(|index| anchor(&holes[*index], holes[seed].axis))
            .collect::<Vec<_>>();
        if let Some((direction, spacing)) = linear(&points, tolerance) {
            result.push(RecognizedHolePattern {
                kind: HolePatternKind::Linear,
                hole_indices: group,
                direction: Some(direction),
                spacing: Some(spacing),
                center: None,
                pattern_radius: None,
                angle_spacing: None,
            });
        } else if let Some((center, radius, angle)) = circular(&points, holes[seed].axis, tolerance)
        {
            result.push(RecognizedHolePattern {
                kind: HolePatternKind::Circular,
                hole_indices: group,
                direction: None,
                spacing: None,
                center: Some(center),
                pattern_radius: Some(radius),
                angle_spacing: Some(angle),
            });
        }
    }
    result
}

fn compatible(
    first: &RecognizedHoleFeature,
    second: &RecognizedHoleFeature,
    tolerance: f32,
) -> bool {
    first.kind == second.kind
        && first.axis.cross(second.axis).length() <= tolerance
        && first.cylindrical_stages.len() == second.cylindrical_stages.len()
        && first
            .cylindrical_stages
            .iter()
            .zip(&second.cylindrical_stages)
            .all(|(a, b)| {
                (a.radius - b.radius).abs() <= tolerance
                    && ((a.maximum - a.minimum) - (b.maximum - b.minimum)).abs() <= tolerance
            })
}

fn anchor(hole: &RecognizedHoleFeature, axis: XYZ<f32>) -> XYZ<f32> {
    hole.origin - axis * hole.origin.dot(axis)
}

fn linear(points: &[XYZ<f32>], tolerance: f32) -> Option<(XYZ<f32>, f32)> {
    let direction = (points[1] - points[0]).normalize();
    if !finite(direction) {
        return None;
    }
    let mut parameters = Vec::with_capacity(points.len());
    for point in points {
        let delta = *point - points[0];
        if (delta - direction * delta.dot(direction)).length() > tolerance {
            return None;
        }
        parameters.push(delta.dot(direction));
    }
    parameters.sort_by(f32::total_cmp);
    let spacing = parameters[1] - parameters[0];
    if spacing <= tolerance
        || parameters
            .windows(2)
            .any(|pair| ((pair[1] - pair[0]) - spacing).abs() > tolerance)
    {
        return None;
    }
    Some((direction, spacing))
}

fn circular(points: &[XYZ<f32>], axis: XYZ<f32>, tolerance: f32) -> Option<(XYZ<f32>, f32, f32)> {
    let u_delta = points[1] - points[0];
    let u_length = u_delta.length();
    if u_length <= tolerance {
        return None;
    }
    let u = u_delta / u_length;
    let v = axis.cross(u).normalize();
    if !finite(v) {
        return None;
    }
    let third = points.iter().skip(2).find_map(|point| {
        let delta = *point - points[0];
        (delta.dot(v).abs() > tolerance).then_some((delta.dot(u), delta.dot(v)))
    })?;
    let center_x = u_length * 0.5;
    let center_y =
        (third.0 * third.0 + third.1 * third.1 - 2.0 * third.0 * center_x) / (2.0 * third.1);
    let center = points[0] + u * center_x + v * center_y;
    let radius = (points[0] - center).length();
    if radius <= tolerance
        || points
            .iter()
            .any(|point| ((*point - center).length() - radius).abs() > tolerance)
    {
        return None;
    }
    let mut angles = points
        .iter()
        .map(|point| {
            let delta = *point - center;
            delta.dot(v).atan2(delta.dot(u)).rem_euclid(TAU)
        })
        .collect::<Vec<_>>();
    angles.sort_by(f32::total_cmp);
    let spacing = TAU / angles.len() as f32;
    for index in 0..angles.len() {
        let next = if index + 1 == angles.len() {
            angles[0] + TAU
        } else {
            angles[index + 1]
        };
        if ((next - angles[index]) - spacing).abs() > tolerance.max(tolerance / radius) {
            return None;
        }
    }
    Some((center, radius, spacing))
}

fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
