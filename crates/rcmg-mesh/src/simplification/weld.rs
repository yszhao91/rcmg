//! 输入网格验证、容差焊接和退化三角形清理。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;

use super::IndexedTriangleMesh;
use super::quadric::Point;
mod policy;
#[cfg(test)]
mod tests;
pub(crate) use policy::{ExactCoordinateWeld, MetricWeld, WeldPolicy};

/// 保留源索引身份的容差焊接结果。
pub(crate) struct WeldResult {
    pub(crate) points: Vec<Point>,
    pub(crate) triangles: Vec<[usize; 3]>,
    pub(crate) source_to_welded: Vec<usize>,
    pub(crate) triangle_sources: Vec<usize>,
}

pub(crate) fn weld(
    mesh: &IndexedTriangleMesh,
    tolerance: f64,
) -> Option<(Vec<Point>, Vec<[usize; 3]>)> {
    let result = weld_with_remap(mesh, tolerance)?;
    Some((result.points, result.triangles))
}

pub(crate) fn weld_with_remap(mesh: &IndexedTriangleMesh, tolerance: f64) -> Option<WeldResult> {
    weld_with_remap_for::<MetricWeld>(mesh, tolerance)
}

pub(crate) fn weld_with_remap_for<P: WeldPolicy>(
    mesh: &IndexedTriangleMesh,
    tolerance: f64,
) -> Option<WeldResult> {
    let mut buckets = BTreeMap::<P::Key, Vec<usize>>::new();
    let mut points = Vec::new();
    let mut remap = Vec::with_capacity(mesh.vertices.len());
    for value in &mesh.vertices {
        let point = value.map(f64::from);
        let key = P::key(point, tolerance);
        // 候选桶只是宽相；沿原距离/精确坐标策略验收后选最早代表，保持源顺序。
        // 只与已接受代表比较，不把 A~B、B~C 连锁扩大成 A~C 的容差合并。
        let found = P::candidate_keys(key)
            .filter_map(|candidate| buckets.get(&candidate))
            .flat_map(|indices| indices.iter().copied())
            .filter(|index| P::accepts(points[*index], point, tolerance))
            .min();
        let index = found.unwrap_or_else(|| {
            let next = points.len();
            points.push(point);
            buckets.entry(key).or_default().push(next);
            next
        });
        remap.push(index);
    }
    let (triangles, triangle_sources): (Vec<_>, Vec<_>) = mesh
        .triangles
        .iter()
        .enumerate()
        .filter_map(|(source, triangle)| {
            let triangle = triangle.map(|index| remap[index]);
            (triangle[0] != triangle[1] && triangle[1] != triangle[2] && triangle[2] != triangle[0])
                .then_some((triangle, source))
        })
        .unzip();
    (!triangles.is_empty()).then_some(WeldResult {
        points,
        triangles,
        source_to_welded: remap,
        triangle_sources,
    })
}
