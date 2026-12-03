//! 原分段重参数化及偏差证书采样。

use crate::{ParametricCurve2D, pcurve::PCurveError};
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};

impl ParametricCurve2D {
    /// 按 `(result_parameter, source_parameter)` 的严格单调对应表构造重参数化曲线。
    ///
    /// 全局仿射且可保持解析类型时返回精确表示；否则返回带最大偏差
    /// 证书的自适应参数折线。
    pub fn piecewise_reparameterized(
        &self,
        correspondence: &[(f32, f32)],
        tolerance: f32,
    ) -> Result<Self, PCurveError> {
        self.validate()?;
        validate_correspondence(correspondence, tolerance)?;
        let first = correspondence[0];
        let last = correspondence[correspondence.len() - 1];
        let scale = (last.1 - first.1) / (last.0 - first.0);
        let offset = first.1 - scale * first.0;
        let map_tolerance = f32::EPSILON
            * correspondence
                .iter()
                .flat_map(|pair| [pair.0.abs(), pair.1.abs()])
                .fold(1.0_f32, f32::max)
            * 32.0;
        // 新开放的小比例Line只接两端点表（其间映射必为仿射）。
        // 原source参数的绝对误差门不能证明微域多节点映射仿射，故该旧降级保持。
        let exact_line_map = !matches!(self, Self::Line { .. })
            || scale.abs() > f32::EPSILON
            || correspondence.len() == 2;
        if exact_line_map
            && correspondence
                .iter()
                .all(|pair| (pair.1 - (scale * pair.0 + offset)).abs() <= map_tolerance)
            && let Ok(exact) = self.affine_reparameterized(scale, offset)
            && (!matches!(self, Self::Line { .. })
                || scale.abs() > f32::EPSILON
                || correspondence.iter().all(|&(target, source)| {
                    let (Ok(actual), Ok(expected)) =
                        (exact.evaluate(target), self.evaluate(source))
                    else {
                        return false;
                    };
                    // 巨大target参数会令新Line系数发生抵消；原tol约束实际UV而非参数表。
                    let point = |p: [f32; 2]| XYZ::new(p[0], p[1], 0.0);
                    matches!(
                        classify_point_distance_f32(point(actual), point(expected), tolerance),
                        Ok(PointDistanceRelation::Within)
                    )
                }))
        {
            return Ok(exact);
        }

        let sampling_correspondence =
            correspondence_with_adaptive_breakpoints(self, correspondence);
        let mut parameters = vec![first.0];
        let mut points = vec![self.evaluate(first.1)?];
        let mut maximum_deviation = 0.0_f32;
        for pair in sampling_correspondence.windows(2) {
            if matches!(self, Self::AdaptivePolyline { .. }) {
                // 映射折点和源折点均已切开后，折线与分段仿射映射的复合仍是精确折线。
                parameters.push(pair[1].0);
                points.push(self.evaluate(pair[1].1)?);
            } else {
                append_reparameterized_interval(
                    self,
                    pair[0],
                    pair[1],
                    tolerance,
                    0,
                    &mut parameters,
                    &mut points,
                    &mut maximum_deviation,
                )?;
            }
        }
        let inherited_deviation = match self {
            Self::AdaptivePolyline { max_deviation, .. } => *max_deviation,
            _ => 0.0,
        };
        let introduced_deviation = if matches!(self, Self::AdaptivePolyline { .. }) {
            0.0
        } else {
            maximum_deviation.max(tolerance)
        };
        let composed_deviation = (inherited_deviation + introduced_deviation).max(f32::EPSILON);
        if !composed_deviation.is_finite() {
            return Err(PCurveError::InvalidParameterMap);
        }
        let result = Self::AdaptivePolyline {
            parameters,
            points,
            max_deviation: composed_deviation,
        };
        result.validate()?;
        Ok(result)
    }
}

/// 把源自适应折线的全部内部折点逆映射到结果参数域。
///
/// 折点是源曲线误差证书的结构边界，不能依赖均匀四分点偶然命中。
fn correspondence_with_adaptive_breakpoints(
    curve: &ParametricCurve2D,
    correspondence: &[(f32, f32)],
) -> Vec<(f32, f32)> {
    let ParametricCurve2D::AdaptivePolyline {
        parameters: source_breakpoints,
        ..
    } = curve
    else {
        return correspondence.to_vec();
    };
    let mut refined = Vec::with_capacity(correspondence.len() + source_breakpoints.len());
    refined.push(correspondence[0]);
    for interval in correspondence.windows(2) {
        let result_span = interval[1].0 - interval[0].0;
        let source_span = interval[1].1 - interval[0].1;
        let source_minimum = interval[0].1.min(interval[1].1);
        let source_maximum = interval[0].1.max(interval[1].1);
        let mut interior = source_breakpoints
            .iter()
            .copied()
            .filter(|parameter| *parameter > source_minimum && *parameter < source_maximum)
            .map(|source_parameter| {
                let fraction = (source_parameter - interval[0].1) / source_span;
                (
                    interval[0].0 + result_span * fraction,
                    source_parameter,
                    fraction,
                )
            })
            .collect::<Vec<_>>();
        interior.sort_by(|first, second| first.2.total_cmp(&second.2));
        refined.extend(
            interior
                .into_iter()
                .map(|(result_parameter, source_parameter, _)| {
                    (result_parameter, source_parameter)
                }),
        );
        refined.push(interval[1]);
    }
    refined
}

fn validate_correspondence(
    correspondence: &[(f32, f32)],
    tolerance: f32,
) -> Result<(), PCurveError> {
    if correspondence.len() < 2 || !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(PCurveError::InvalidParameterMap);
    }
    let result_direction = (correspondence[1].0 - correspondence[0].0).signum();
    let source_direction = (correspondence[1].1 - correspondence[0].1).signum();
    if result_direction == 0.0 || source_direction == 0.0 {
        return Err(PCurveError::InvalidParameterMap);
    }
    if correspondence
        .iter()
        .any(|pair| !pair.0.is_finite() || !pair.1.is_finite())
        || correspondence.windows(2).any(|pair| {
            (pair[1].0 - pair[0].0).signum() != result_direction
                || (pair[1].1 - pair[0].1).signum() != source_direction
        })
    {
        return Err(PCurveError::InvalidParameterMap);
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
fn append_reparameterized_interval(
    curve: &ParametricCurve2D,
    start: (f32, f32),
    end: (f32, f32),
    tolerance: f32,
    depth: usize,
    parameters: &mut Vec<f32>,
    points: &mut Vec<[f32; 2]>,
    maximum_deviation: &mut f32,
) -> Result<(), PCurveError> {
    const MAX_DEPTH: usize = 16;
    let start_point = *points.last().ok_or(PCurveError::InvalidParameterMap)?;
    let end_point = curve.evaluate(end.1)?;
    let mut local_maximum = 0.0_f32;
    for fraction in [0.25_f32, 0.5, 0.75] {
        let source_parameter = start.1 + (end.1 - start.1) * fraction;
        let actual = curve.evaluate(source_parameter)?;
        let chord = [
            start_point[0] + (end_point[0] - start_point[0]) * fraction,
            start_point[1] + (end_point[1] - start_point[1]) * fraction,
        ];
        local_maximum = local_maximum.max(distance(actual, chord));
    }
    let scale = start_point
        .iter()
        .chain(end_point.iter())
        .map(|value| value.abs())
        .fold(1.0_f32, f32::max);
    let effective_tolerance = tolerance.max(f32::EPSILON * scale * 32.0);
    if local_maximum <= effective_tolerance {
        *maximum_deviation = maximum_deviation.max(local_maximum);
        parameters.push(end.0);
        points.push(end_point);
        return Ok(());
    }
    if depth >= MAX_DEPTH {
        return Err(PCurveError::InvalidParameterMap);
    }
    let middle = ((start.0 + end.0) * 0.5, (start.1 + end.1) * 0.5);
    if middle.0.to_bits() == start.0.to_bits() || middle.0.to_bits() == end.0.to_bits() {
        return Err(PCurveError::InvalidParameterMap);
    }
    append_reparameterized_interval(
        curve,
        start,
        middle,
        tolerance,
        depth + 1,
        parameters,
        points,
        maximum_deviation,
    )?;
    append_reparameterized_interval(
        curve,
        middle,
        end,
        tolerance,
        depth + 1,
        parameters,
        points,
        maximum_deviation,
    )
}

pub(super) fn distance(first: [f32; 2], second: [f32; 2]) -> f32 {
    let x = first[0] - second[0];
    let y = first[1] - second[1];
    (x * x + y * y).sqrt()
}
