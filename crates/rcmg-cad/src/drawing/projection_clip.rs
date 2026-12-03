//! 投影派生几何的模型空间半空间裁剪。

use alloc::vec::Vec;

use rcmg_core::XYZ;

use super::DrawingProjectionHalfSpace;

pub(super) fn clip_polyline(
    points: &[XYZ<f32>],
    half_space: DrawingProjectionHalfSpace,
    tolerance: f32,
) -> Vec<Vec<XYZ<f32>>> {
    let mut runs = Vec::new();
    let mut current = Vec::new();
    for segment in points.windows(2) {
        let Some([start, end]) = clip_segment(
            segment[0], segment[1], half_space, tolerance,
        ) else {
            finish_run(&mut runs, &mut current);
            continue;
        };
        if current.last().is_some_and(|point| near(*point, start, tolerance)) {
            if !near(*current.last().unwrap_or(&start), end, tolerance) {
                current.push(end);
            }
        } else {
            finish_run(&mut runs, &mut current);
            current.push(start);
            if !near(start, end, tolerance) { current.push(end); }
        }
    }
    finish_run(&mut runs, &mut current);
    runs
}

pub(super) fn clip_triangle(
    triangle: [XYZ<f32>; 3],
    half_space: DrawingProjectionHalfSpace,
    tolerance: f32,
) -> Vec<[XYZ<f32>; 3]> {
    let mut polygon = triangle.into_iter().collect::<Vec<_>>();
    let input = core::mem::take(&mut polygon);
    for index in 0..input.len() {
        let start = input[index];
        let end = input[(index + 1) % input.len()];
        let start_distance = distance(start, half_space);
        let end_distance = distance(end, half_space);
        let start_inside = start_distance >= -tolerance;
        let end_inside = end_distance >= -tolerance;
        match (start_inside, end_inside) {
            (true, true) => polygon.push(end),
            (true, false) => polygon.push(intersection(
                start, end, start_distance, end_distance,
            )),
            (false, true) => {
                polygon.push(intersection(start, end, start_distance, end_distance));
                polygon.push(end);
            }
            (false, false) => {}
        }
    }
    if polygon.len() < 3 { return Vec::new() }
    let mut triangles = Vec::with_capacity(polygon.len().saturating_sub(2));
    for index in 1..polygon.len() - 1 {
        triangles.push([polygon[0], polygon[index], polygon[index + 1]]);
    }
    triangles
}

fn clip_segment(
    start: XYZ<f32>,
    end: XYZ<f32>,
    half_space: DrawingProjectionHalfSpace,
    tolerance: f32,
) -> Option<[XYZ<f32>; 2]> {
    let start_distance = distance(start, half_space);
    let end_distance = distance(end, half_space);
    let start_inside = start_distance >= -tolerance;
    let end_inside = end_distance >= -tolerance;
    match (start_inside, end_inside) {
        (true, true) => Some([start, end]),
        (true, false) => Some([
            start,
            intersection(start, end, start_distance, end_distance),
        ]),
        (false, true) => Some([
            intersection(start, end, start_distance, end_distance),
            end,
        ]),
        (false, false) => None,
    }
}

fn distance(point: XYZ<f32>, half_space: DrawingProjectionHalfSpace) -> f32 {
    let signed = half_space.normal.dot(point - half_space.origin);
    if half_space.keep_positive { signed } else { -signed }
}

fn intersection(
    start: XYZ<f32>,
    end: XYZ<f32>,
    start_distance: f32,
    end_distance: f32,
) -> XYZ<f32> {
    let denominator = start_distance - end_distance;
    if denominator.abs() <= 1.0e-20 { return (start + end) * 0.5 }
    start + (end - start) * (start_distance / denominator).clamp(0.0, 1.0)
}

fn finish_run(output: &mut Vec<Vec<XYZ<f32>>>, current: &mut Vec<XYZ<f32>>) {
    if current.len() >= 2 { output.push(core::mem::take(current)); }
    else { current.clear(); }
}

fn near(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    (first - second).length() <= tolerance
}
