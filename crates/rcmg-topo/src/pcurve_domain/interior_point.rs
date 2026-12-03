//! 修剪参数域的稳定内部探针搜索。

extern crate alloc;

use alloc::vec::Vec;

use super::{ParameterFaceLocation, TessellatedParameterFace};

/// 先走常数成本候选，再以环顶点层之间的扫描线覆盖凹域、孔洞和狭长材料带。
pub(super) fn find(domain: &TessellatedParameterFace) -> Option<[f32; 2]> {
    if let Some(point) = find_with_tolerance(domain, domain.tolerance) {
        return Some(point);
    }

    // 离散容差可能大于布尔运算生成的合法狭长面宽度。探针搜索可以降低边界
    // 净空，但不得低于当前参数坐标的一 ULP 尺度，否则 Inside 结论不可复现。
    let numeric_floor = coordinate_scale(domain) * f32::EPSILON;
    let relaxed = (domain.tolerance * 0.25).max(numeric_floor);
    (relaxed < domain.tolerance).then(|| find_with_tolerance(domain, relaxed))?
}

fn find_with_tolerance(domain: &TessellatedParameterFace, tolerance: f32) -> Option<[f32; 2]> {
    let centroid = vertex_centroid(&domain.outer)?;
    if domain.classify_with_tolerance(centroid, tolerance) == ParameterFaceLocation::Inside {
        return Some(centroid);
    }

    if let Some(candidate) = scanline_candidate(domain, tolerance) {
        return Some(candidate);
    }

    // 扫描线只覆盖具有可分辨二维面积的域。最后保留局部边内偏移，兼容极小但
    // 仍高于分类容差的楔形面片，并使用多级距离而不是依赖模型整体尺度。
    let area_sign = super::signed_area(&domain.outer).signum();
    let extent = super::parameter_extent(&domain.outer).max(tolerance * 8.0);
    let offsets = [
        tolerance * 1.5,
        tolerance * 2.0,
        tolerance * 4.0,
        extent * 1.0e-6,
        extent * 1.0e-5,
        extent * 1.0e-4,
    ];
    for offset in offsets {
        for index in 0..domain.outer.len() {
            let start = domain.outer[index];
            let end = domain.outer[(index + 1) % domain.outer.len()];
            let edge = [end[0] - start[0], end[1] - start[1]];
            let length = edge[0].hypot(edge[1]);
            if length <= tolerance {
                continue;
            }
            let midpoint = [(start[0] + end[0]) * 0.5, (start[1] + end[1]) * 0.5];
            let candidate = [
                midpoint[0] - edge[1] / length * area_sign * offset,
                midpoint[1] + edge[0] / length * area_sign * offset,
            ];
            if domain.classify_with_tolerance(candidate, tolerance) == ParameterFaceLocation::Inside
            {
                return Some(candidate);
            }
        }
    }
    None
}

fn coordinate_scale(domain: &TessellatedParameterFace) -> f32 {
    domain
        .outer
        .iter()
        .chain(domain.holes.iter().flat_map(|hole| hole.iter()))
        .flat_map(|point| point.iter())
        .map(|coordinate| coordinate.abs())
        .fold(1.0_f32, f32::max)
}

fn vertex_centroid(points: &[[f32; 2]]) -> Option<[f32; 2]> {
    if points.is_empty() {
        return None;
    }
    Some([
        points.iter().map(|point| point[0]).sum::<f32>() / points.len() as f32,
        points.iter().map(|point| point[1]).sum::<f32>() / points.len() as f32,
    ])
}

fn scanline_candidate(domain: &TessellatedParameterFace, tolerance: f32) -> Option<[f32; 2]> {
    let mut levels = domain
        .outer
        .iter()
        .chain(domain.holes.iter().flat_map(|hole| hole.iter()))
        .map(|point| point[1])
        .filter(|value| value.is_finite())
        .collect::<Vec<_>>();
    levels.sort_by(f32::total_cmp);
    levels.dedup_by(|first, second| *first == *second);

    let mut best = None::<([f32; 2], f32)>;
    for level_pair in levels.windows(2) {
        let height = level_pair[1] - level_pair[0];
        if height <= tolerance * 2.0 {
            continue;
        }
        let y = (level_pair[0] + level_pair[1]) * 0.5;
        let mut intersections = Vec::new();
        append_intersections(&mut intersections, &domain.outer, y);
        for hole in &domain.holes {
            append_intersections(&mut intersections, hole, y);
        }
        intersections.sort_by(f32::total_cmp);
        intersections.dedup_by(|first, second| (*first - *second).abs() <= tolerance);
        for x_pair in intersections.windows(2) {
            let width = x_pair[1] - x_pair[0];
            if width <= tolerance * 2.0 {
                continue;
            }
            let candidate = [(x_pair[0] + x_pair[1]) * 0.5, y];
            if domain.classify_with_tolerance(candidate, tolerance) != ParameterFaceLocation::Inside
            {
                continue;
            }
            let clearance = width.min(height);
            if best.is_none_or(|(_, best_clearance)| clearance > best_clearance) {
                best = Some((candidate, clearance));
            }
        }
    }
    best.map(|(candidate, _)| candidate)
}

fn append_intersections(intersections: &mut Vec<f32>, ring: &[[f32; 2]], y: f32) {
    for index in 0..ring.len() {
        let start = ring[index];
        let end = ring[(index + 1) % ring.len()];
        if (start[1] > y) == (end[1] > y) {
            continue;
        }
        let parameter = (y - start[1]) / (end[1] - start[1]);
        intersections.push(start[0] + (end[0] - start[0]) * parameter);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scanline_finds_material_between_narrow_outer_and_hole_boundaries() {
        let domain = TessellatedParameterFace::new(
            vec![[0.0, 0.0], [10.0, 0.0], [10.0, 2.0e-4], [0.0, 2.0e-4]],
            vec![vec![
                [5.0e-4, 5.0e-5],
                [9.9995, 5.0e-5],
                [9.9995, 1.5e-4],
                [5.0e-4, 1.5e-4],
            ]],
            1.0e-6,
        );

        let point = find(&domain).expect("狭长带孔参数域应存在严格内部点");
        assert_eq!(domain.classify(point), ParameterFaceLocation::Inside);
    }

    #[test]
    fn scanline_finds_point_in_concave_domain() {
        let domain = TessellatedParameterFace::new(
            vec![
                [0.0, 0.0],
                [4.0, 0.0],
                [4.0, 1.0],
                [1.0, 1.0],
                [1.0, 3.0],
                [4.0, 3.0],
                [4.0, 4.0],
                [0.0, 4.0],
            ],
            Vec::new(),
            1.0e-6,
        );

        let point = find(&domain).expect("凹参数域应存在严格内部点");
        assert_eq!(domain.classify(point), ParameterFaceLocation::Inside);
    }

    #[test]
    fn interior_search_separates_probe_clearance_from_tessellation_tolerance() {
        let domain = TessellatedParameterFace::new(
            vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.5e-3], [0.0, 1.5e-3]],
            Vec::new(),
            1.0e-3,
        );

        assert_eq!(
            domain.classify([0.5, 0.75e-3]),
            ParameterFaceLocation::Boundary
        );
        assert!(find(&domain).is_some(), "合法狭长面应能建立拓扑内部探针");
    }
}
