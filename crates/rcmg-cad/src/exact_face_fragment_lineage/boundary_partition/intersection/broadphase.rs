//! 参数域线段求交的确定性二维 AABB broadphase。

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::{collections::BTreeSet, vec::Vec};

use super::Sample;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct CandidatePair {
    pub first: usize,
    pub second: usize,
}

#[derive(Debug, Clone, Copy)]
struct SegmentBox {
    segment: usize,
    min_u: f32,
    max_u: f32,
    min_v: f32,
    max_v: f32,
}

pub(super) fn candidate_pairs(
    first: &[Sample],
    second: &[Sample],
    period: f32,
    tolerance: f32,
    max_pairs: usize,
) -> Result<Vec<CandidatePair>, usize> {
    let mut first_boxes = segment_boxes(first, 0.0);
    let base_second = segment_boxes(second, 0.0);
    if first_boxes.is_empty() || base_second.is_empty() {
        return Ok(Vec::new());
    }
    let first_min = first_boxes
        .iter()
        .map(|item| item.min_u)
        .fold(f32::INFINITY, f32::min);
    let first_max = first_boxes
        .iter()
        .map(|item| item.max_u)
        .fold(f32::NEG_INFINITY, f32::max);
    let mut second_boxes = periodic_images(
        &base_second,
        first_min,
        first_max,
        period,
        tolerance,
    );
    first_boxes.sort_by(box_order);
    second_boxes.sort_by(box_order);

    let mut active = Vec::<SegmentBox>::new();
    let mut next_second = 0_usize;
    let mut result = BTreeSet::new();
    for first_box in first_boxes {
        while next_second < second_boxes.len()
            && second_boxes[next_second].min_u <= first_box.max_u + tolerance
        {
            active.push(second_boxes[next_second]);
            next_second += 1;
        }
        active.retain(|item| item.max_u + tolerance >= first_box.min_u);
        for second_box in &active {
            if intervals_overlap(
                first_box.min_v,
                first_box.max_v,
                second_box.min_v,
                second_box.max_v,
                tolerance,
            ) {
                result.insert(CandidatePair {
                    first: first_box.segment,
                    second: second_box.segment,
                });
                if result.len() > max_pairs {
                    return Err(result.len());
                }
            }
        }
    }
    Ok(result.into_iter().collect())
}

fn segment_boxes(samples: &[Sample], u_shift: f32) -> Vec<SegmentBox> {
    samples
        .windows(2)
        .enumerate()
        .map(|(segment, points)| SegmentBox {
            segment,
            min_u: points[0].point[0].min(points[1].point[0]) + u_shift,
            max_u: points[0].point[0].max(points[1].point[0]) + u_shift,
            min_v: points[0].point[1].min(points[1].point[1]),
            max_v: points[0].point[1].max(points[1].point[1]),
        })
        .collect()
}

fn periodic_images(
    source: &[SegmentBox],
    target_min: f32,
    target_max: f32,
    period: f32,
    tolerance: f32,
) -> Vec<SegmentBox> {
    if !period.is_finite() || period <= 0.0 {
        return source.to_vec();
    }
    let mut result = Vec::new();
    for item in source {
        let first_shift = ((target_min - tolerance - item.max_u) / period).ceil() as i64;
        let last_shift = ((target_max + tolerance - item.min_u) / period).floor() as i64;
        for shift_index in first_shift..=last_shift {
            let shift = shift_index as f32 * period;
            result.push(SegmentBox {
                min_u: item.min_u + shift,
                max_u: item.max_u + shift,
                ..*item
            });
        }
    }
    result
}

fn box_order(first: &SegmentBox, second: &SegmentBox) -> core::cmp::Ordering {
    first
        .min_u
        .total_cmp(&second.min_u)
        .then_with(|| first.max_u.total_cmp(&second.max_u))
        .then_with(|| first.segment.cmp(&second.segment))
}

fn intervals_overlap(
    first_min: f32,
    first_max: f32,
    second_min: f32,
    second_max: f32,
    tolerance: f32,
) -> bool {
    first_min <= second_max + tolerance && second_min <= first_max + tolerance
}
