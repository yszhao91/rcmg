//! 原面边界对齐算法的机械迁移，不改变数值与排序。

use super::{BRepTopology, FaceId, FaceOrientation, TessellationError, TessellationOptions, curve};
use alloc::{collections::BTreeMap, vec::Vec};
use rcmg_core::XYZ;

pub(super) fn align_to_effective_outer_boundary(
    brep: &BRepTopology,
    face_id: FaceId,
    orientation: FaceOrientation,
    triangles: &mut [[XYZ<f32>; 3]],
    options: TessellationOptions,
) -> Result<bool, TessellationError> {
    let face = brep
        .get_face(face_id)
        .ok_or(TessellationError::InvalidTopology("面不存在"))?;
    let outer = brep
        .get_loop(face.outer_loop)
        .ok_or(TessellationError::InvalidTopology("面外环不存在"))?;
    let boundary = triangle_boundary_edges(triangles);
    let mut occurrence_counts = BTreeMap::<usize, usize>::new();
    for occurrence in &outer.edges {
        *occurrence_counts.entry(occurrence.edge_id.0).or_default() += 1;
    }
    for occurrence in &outer.edges {
        let edge = brep
            .get_edge(occurrence.edge_id)
            .ok_or(TessellationError::InvalidTopology("外环引用的边不存在"))?;
        if edge.degenerate
            || occurrence_counts
                .get(&occurrence.edge_id.0)
                .is_some_and(|count| *count > 1)
        {
            continue;
        }
        let mut samples = curve::sample_oriented_edge(brep, occurrence, options)?;
        if orientation == FaceOrientation::Reversed {
            samples.reverse();
        }
        for segment in samples.windows(2) {
            let expected = segment[1] - segment[0];
            if expected.length() <= options.chord_tolerance {
                continue;
            }
            if let Some(alignment) = strongest_boundary_alignment(
                &boundary,
                segment[0],
                expected,
                options.chord_tolerance,
            ) {
                if alignment < 0.0 {
                    for triangle in triangles {
                        triangle.swap(1, 2);
                    }
                    return Ok(true);
                }
                return Ok(false);
            }
        }
    }
    Ok(false)
}

fn triangle_boundary_edges(triangles: &[[XYZ<f32>; 3]]) -> Vec<[XYZ<f32>; 2]> {
    let mut edges = BTreeMap::new();
    for triangle in triangles {
        for edge in [
            [triangle[0], triangle[1]],
            [triangle[1], triangle[2]],
            [triangle[2], triangle[0]],
        ] {
            let key = undirected_edge_key(edge);
            let entry = edges.entry(key).or_insert((0_usize, edge));
            entry.0 += 1;
        }
    }
    edges
        .into_values()
        .filter_map(|(count, edge)| (count == 1).then_some(edge))
        .collect()
}

fn strongest_boundary_alignment(
    boundary: &[[XYZ<f32>; 2]],
    start: XYZ<f32>,
    expected: XYZ<f32>,
    chord_tolerance: f32,
) -> Option<f32> {
    let scale = start.x.abs().max(start.y.abs()).max(start.z.abs()).max(1.0);
    let point_tolerance = chord_tolerance.max(scale * f32::EPSILON * 32.0) * 2.0;
    let expected = expected.normalize();
    boundary
        .iter()
        .filter_map(|edge| {
            let touches_start = (edge[0] - start).length() <= point_tolerance
                || (edge[1] - start).length() <= point_tolerance;
            let direction = edge[1] - edge[0];
            (touches_start && direction.length() > point_tolerance)
                .then(|| expected.dot(direction.normalize()))
        })
        .max_by(|left, right| left.abs().total_cmp(&right.abs()))
        .filter(|alignment| alignment.abs() >= 0.5)
}

fn undirected_edge_key(edge: [XYZ<f32>; 2]) -> ([u32; 3], [u32; 3]) {
    let first = point_key(edge[0]);
    let second = point_key(edge[1]);
    if first <= second {
        (first, second)
    } else {
        (second, first)
    }
}

fn point_key(point: XYZ<f32>) -> [u32; 3] {
    [
        canonical_bits(point.x),
        canonical_bits(point.y),
        canonical_bits(point.z),
    ]
}

fn canonical_bits(value: f32) -> u32 {
    if value == 0.0 {
        0.0_f32.to_bits()
    } else {
        value.to_bits()
    }
}
