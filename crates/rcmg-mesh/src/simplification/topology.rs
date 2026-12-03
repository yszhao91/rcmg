//! 流形 link condition、边界、锐边和翻面约束。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

use super::quadric::{Point, dot, normal};

pub(super) struct FeatureTopology {
    pub(super) incidences: BTreeMap<(usize, usize), Vec<usize>>,
    pub(super) protected_vertices: BTreeSet<usize>,
    pub(super) protected_edges: BTreeSet<(usize, usize)>,
}

/// 拒绝已包含同一无向三角形多次的输入复形。
pub(super) fn faces_are_unique(triangles: &[[usize; 3]]) -> bool {
    let mut faces = BTreeSet::new();
    triangles
        .iter()
        .all(|triangle| faces.insert(face_key(*triangle)))
}

/// 检查一次边收缩不会生成重复的非退化三角形。
pub(super) fn preserves_unique_faces(edge: (usize, usize), triangles: &[[usize; 3]]) -> bool {
    let mut faces = BTreeSet::new();
    for triangle in triangles {
        let collapsed = triangle.map(|vertex| if vertex == edge.1 { edge.0 } else { vertex });
        if collapsed[0] == collapsed[1]
            || collapsed[1] == collapsed[2]
            || collapsed[2] == collapsed[0]
        {
            continue;
        }
        if !faces.insert(face_key(collapsed)) {
            return false;
        }
    }
    true
}

pub(super) fn classify(
    points: &[Point],
    triangles: &[[usize; 3]],
    preserve_boundaries: bool,
    feature_angle_degrees: f64,
) -> FeatureTopology {
    let mut incidences = BTreeMap::<_, Vec<_>>::new();
    for (index, triangle) in triangles.iter().enumerate() {
        for edge in [
            (triangle[0], triangle[1]),
            (triangle[1], triangle[2]),
            (triangle[2], triangle[0]),
        ] {
            incidences.entry(order(edge)).or_default().push(index);
        }
    }
    let mut protected_edges = BTreeSet::new();
    let threshold = feature_angle_degrees.to_radians().cos();
    for (edge, faces) in &incidences {
        if preserve_boundaries && faces.len() == 1 {
            protected_edges.insert(*edge);
            continue;
        }
        if faces.len() != 2 {
            continue;
        }
        let left = triangles[faces[0]];
        let right = triangles[faces[1]];
        if let (Some(a), Some(b)) = (
            normal(points[left[0]], points[left[1]], points[left[2]]),
            normal(points[right[0]], points[right[1]], points[right[2]]),
        ) && dot(a, b) < threshold
        {
            protected_edges.insert(*edge);
        }
    }
    let protected_vertices = protected_edges
        .iter()
        .flat_map(|edge| [edge.0, edge.1])
        .collect();
    FeatureTopology {
        incidences,
        protected_vertices,
        protected_edges,
    }
}

pub(super) fn valid_collapse(
    edge: (usize, usize),
    point: Point,
    points: &[Point],
    triangles: &[[usize; 3]],
    features: &FeatureTopology,
) -> bool {
    let Some(faces) = features.incidences.get(&edge) else {
        return false;
    };
    if faces.is_empty() || faces.len() > 2 || !link_condition(edge, triangles) {
        return false;
    }
    let left = features.protected_vertices.contains(&edge.0);
    let right = features.protected_vertices.contains(&edge.1);
    if left != right || (left && right && !features.protected_edges.contains(&edge)) {
        return false;
    }
    preserves_orientation(edge, point, points, triangles)
}

fn link_condition(edge: (usize, usize), triangles: &[[usize; 3]]) -> bool {
    let mut left = BTreeSet::new();
    let mut right = BTreeSet::new();
    let mut opposite = BTreeSet::new();
    for triangle in triangles {
        if triangle.contains(&edge.0) {
            left.extend(triangle.iter().copied().filter(|item| *item != edge.0));
        }
        if triangle.contains(&edge.1) {
            right.extend(triangle.iter().copied().filter(|item| *item != edge.1));
        }
        if triangle.contains(&edge.0) && triangle.contains(&edge.1) {
            opposite.extend(
                triangle
                    .iter()
                    .copied()
                    .filter(|item| *item != edge.0 && *item != edge.1),
            );
        }
    }
    left.intersection(&right).copied().collect::<BTreeSet<_>>() == opposite
}

fn preserves_orientation(
    edge: (usize, usize),
    point: Point,
    points: &[Point],
    triangles: &[[usize; 3]],
) -> bool {
    triangles
        .iter()
        .filter(|triangle| triangle.contains(&edge.0) || triangle.contains(&edge.1))
        .all(|triangle| {
            let before = normal(
                points[triangle[0]],
                points[triangle[1]],
                points[triangle[2]],
            );
            let mut after = triangle.map(|index| points[index]);
            for index in 0..3 {
                if triangle[index] == edge.0 || triangle[index] == edge.1 {
                    after[index] = point;
                }
            }
            if after[0] == after[1] || after[1] == after[2] || after[2] == after[0] {
                return true;
            }
            match (before, normal(after[0], after[1], after[2])) {
                (Some(a), Some(b)) => dot(a, b) > 0.1,
                _ => false,
            }
        })
}

fn order(edge: (usize, usize)) -> (usize, usize) {
    if edge.0 < edge.1 {
        edge
    } else {
        (edge.1, edge.0)
    }
}

fn face_key(mut triangle: [usize; 3]) -> [usize; 3] {
    triangle.sort_unstable();
    triangle
}
