//! 原三角绕序与边出现关系，数值无修改。
use crate::IndexedTriangleMesh;
use alloc::{
    collections::{BTreeMap, VecDeque},
    vec,
    vec::Vec,
};
pub(super) fn orient_triangles(mesh: &IndexedTriangleMesh) -> Vec<[usize; 3]> {
    let mut incidences = BTreeMap::<(usize, usize), Vec<(usize, bool)>>::new();
    for (face, triangle) in mesh.triangles.iter().copied().enumerate() {
        for edge in triangle_edges(triangle) {
            incidences
                .entry(order(edge))
                .or_default()
                .push((face, edge.0 <= edge.1));
        }
    }
    let mut flips = vec![None; mesh.triangles.len()];
    for seed in 0..mesh.triangles.len() {
        if flips[seed].is_some() {
            continue;
        }
        flips[seed] = Some(false);
        let mut queue = VecDeque::from([seed]);
        while let Some(face) = queue.pop_front() {
            let current_flip = flips[face].unwrap_or(false);
            for edge in triangle_edges(mesh.triangles[face]) {
                let direction = edge.0 <= edge.1;
                for &(adjacent, adjacent_direction) in &incidences[&order(edge)] {
                    if adjacent == face {
                        continue;
                    }
                    let required = current_flip ^ (direction == adjacent_direction);
                    if flips[adjacent].is_none() {
                        flips[adjacent] = Some(required);
                        queue.push_back(adjacent);
                    }
                }
            }
        }
    }
    let mut output = mesh.triangles.clone();
    for (triangle, flip) in output.iter_mut().zip(flips) {
        if flip.unwrap_or(false) {
            triangle.swap(1, 2);
        }
    }
    output
}

pub(super) fn triangle_edges(triangle: [usize; 3]) -> [(usize, usize); 3] {
    [
        (triangle[0], triangle[1]),
        (triangle[1], triangle[2]),
        (triangle[2], triangle[0]),
    ]
}
pub(super) fn order(edge: (usize, usize)) -> (usize, usize) {
    if edge.0 <= edge.1 {
        edge
    } else {
        (edge.1, edge.0)
    }
}
