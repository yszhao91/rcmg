//! 等权多项式 B-spline 的精确结点插入与 Bézier 跨距提取。

extern crate alloc;

use alloc::vec;
use alloc::vec::Vec;

pub(super) struct PolynomialBezierSpan<const DIMENSION: usize> {
    pub start: f32,
    pub end: f32,
    pub controls: Vec<[f64; DIMENSION]>,
}

/// 将任意合法的正等权 B-spline 分解为几何等价的 Bézier 跨距。
pub(super) fn decompose_polynomial_nurbs<const DIMENSION: usize>(
    degree: usize,
    controls: &[[f32; DIMENSION]],
    weights: &[f32],
    knots: &[f32],
) -> Option<Vec<PolynomialBezierSpan<DIMENSION>>> {
    if degree == 0
        || controls.len() != weights.len()
        || knots.len() != controls.len() + degree + 1
        || controls.len() <= degree
        || weights.is_empty()
        || !weights[0].is_finite()
        || weights[0] <= 0.0
        || weights
            .iter()
            .any(|weight| weight.to_bits() != weights[0].to_bits())
        || knots.iter().any(|knot| !knot.is_finite())
        || knots.windows(2).any(|pair| pair[1] < pair[0])
    {
        return None;
    }
    let domain = (knots[degree], knots[controls.len()]);
    if domain.1 <= domain.0
        || knot_multiplicity(knots, domain.0) < degree
        || knot_multiplicity(knots, domain.1) < degree
    {
        return None;
    }
    let mut refined_controls = controls
        .iter()
        .map(|point| point.map(|coordinate| coordinate as f64))
        .collect::<Vec<_>>();
    let mut refined_knots = knots.to_vec();
    let mut internal = Vec::new();
    for knot in knots.iter().copied() {
        if knot > domain.0
            && knot < domain.1
            && internal
                .last()
                .is_none_or(|existing: &f32| existing.to_bits() != knot.to_bits())
        {
            internal.push(knot);
        }
    }
    for knot in internal {
        while knot_multiplicity(&refined_knots, knot) < degree {
            insert_knot_once(degree, &mut refined_controls, &mut refined_knots, knot)?;
        }
    }
    let mut result = Vec::new();
    for span_index in degree..refined_controls.len() {
        let start = refined_knots[span_index];
        let end = refined_knots[span_index + 1];
        if end <= start || start < domain.0 || end > domain.1 {
            continue;
        }
        result.push(PolynomialBezierSpan {
            start,
            end,
            controls: refined_controls[span_index - degree..=span_index].to_vec(),
        });
    }
    (!result.is_empty()).then_some(result)
}

fn insert_knot_once<const DIMENSION: usize>(
    degree: usize,
    controls: &mut Vec<[f64; DIMENSION]>,
    knots: &mut Vec<f32>,
    knot: f32,
) -> Option<()> {
    let last_control = controls.len().checked_sub(1)?;
    let span = (degree..=last_control)
        .find(|index| knots[*index] <= knot && knot < knots[*index + 1])?;
    let multiplicity = knot_multiplicity(knots, knot);
    if multiplicity >= degree {
        return Some(());
    }
    let mut next = vec![[0.0; DIMENSION]; controls.len() + 1];
    next[..=span - degree].copy_from_slice(&controls[..=span - degree]);
    next[span - multiplicity + 1..last_control + 2]
        .copy_from_slice(&controls[span - multiplicity..last_control + 1]);
    for index in span - degree + 1..=span - multiplicity {
        let denominator = knots[index + degree] - knots[index];
        if denominator <= 0.0 {
            return None;
        }
        let alpha = ((knot - knots[index]) / denominator) as f64;
        for coordinate in 0..DIMENSION {
            next[index][coordinate] = controls[index - 1][coordinate] * (1.0 - alpha)
                + controls[index][coordinate] * alpha;
        }
    }
    controls.clear();
    controls.extend(next);
    knots.insert(span + 1, knot);
    Some(())
}

fn knot_multiplicity(knots: &[f32], value: f32) -> usize {
    knots
        .iter()
        .filter(|knot| knot.to_bits() == value.to_bits())
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_internal_knot_and_extracts_continuous_bezier_spans() {
        let spans = decompose_polynomial_nurbs(
            2,
            &[[0.0, 0.0], [1.0, 2.0], [2.0, 2.0], [3.0, 0.0]],
            &[1.0; 4],
            &[0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
        )
        .expect("合法二次 B-spline 应可执行精确 Bézier 分解");

        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0].end.to_bits(), spans[1].start.to_bits());
        assert_eq!(spans[0].controls[2], spans[1].controls[0]);
    }
}
