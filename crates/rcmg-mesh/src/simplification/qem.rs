//! 确定性二次误差边折叠调度。

use alloc::{vec, vec::Vec};

use super::quadric::{Point, add, evaluate, optimal};
use super::{
    IndexedTriangleMesh, MeshSimplificationError, MeshSimplificationOptions,
    MeshSimplificationReport, MeshSimplificationResult,
};

#[derive(Clone, Copy)]
struct Candidate {
    edge: (usize, usize),
    point: Point,
    error: f64,
}

pub(super) fn simplify(
    input: &IndexedTriangleMesh,
    options: MeshSimplificationOptions,
) -> Result<MeshSimplificationResult, MeshSimplificationError> {
    validate(input, options)?;
    let original = input.triangles.len();
    let (mut points, mut triangles) = super::weld::weld(input, options.weld_tolerance)
        .ok_or(MeshSimplificationError::InvalidMesh)?;
    if !super::topology::faces_are_unique(&triangles) {
        return Err(MeshSimplificationError::InvalidMesh);
    }
    let initial_features = super::topology::classify(
        &points,
        &triangles,
        options.preserve_boundaries,
        options.feature_angle_degrees,
    );
    let mut quadrics = super::quadric::build(&points, &triangles, &initial_features);
    let mut active = vec![true; points.len()];
    let mut collapses = 0;
    let mut maximum = 0.0_f64;
    while triangles.len() > options.target_triangle_count && collapses < options.maximum_collapses {
        let features = super::topology::classify(
            &points,
            &triangles,
            options.preserve_boundaries,
            options.feature_angle_degrees,
        );
        let mut best: Option<Candidate> = None;
        for edge in features.incidences.keys().copied() {
            let quadric = add(quadrics[edge.0], quadrics[edge.1]);
            let point = optimal(quadric, points[edge.0], points[edge.1]);
            if !super::topology::valid_collapse(edge, point, &points, &triangles, &features)
                || !super::topology::preserves_unique_faces(edge, &triangles)
            {
                continue;
            }
            let error = evaluate(quadric, point).max(0.0).sqrt();
            if error > options.maximum_error {
                continue;
            }
            let candidate = Candidate { edge, point, error };
            if best
                .is_none_or(|value| (candidate.error, candidate.edge) < (value.error, value.edge))
            {
                best = Some(candidate);
            }
        }
        let Some(candidate) = best else { break };
        let (keep, remove) = candidate.edge;
        points[keep] = candidate.point;
        quadrics[keep] = add(quadrics[keep], quadrics[remove]);
        active[remove] = false;
        for triangle in &mut triangles {
            for index in triangle {
                if *index == remove {
                    *index = keep;
                }
            }
        }
        triangles.retain(|triangle| {
            triangle[0] != triangle[1] && triangle[1] != triangle[2] && triangle[2] != triangle[0]
        });
        collapses += 1;
        maximum = maximum.max(candidate.error);
    }
    let mut remap = vec![usize::MAX; points.len()];
    let mut vertices = Vec::new();
    for (index, point) in points.into_iter().enumerate() {
        if active[index] && triangles.iter().any(|triangle| triangle.contains(&index)) {
            remap[index] = vertices.len();
            vertices.push(point.map(|value| value as f32));
        }
    }
    let triangles = triangles
        .into_iter()
        .map(|triangle| triangle.map(|index| remap[index]))
        .collect::<Vec<_>>();
    let result_count = triangles.len();
    Ok(MeshSimplificationResult {
        mesh: IndexedTriangleMesh {
            vertices,
            triangles,
        },
        report: MeshSimplificationReport {
            source_fingerprint: super::mesh_content_fingerprint(input),
            original_triangle_count: original,
            result_triangle_count: result_count,
            collapse_count: collapses,
            maximum_accepted_error: maximum,
            target_reached: result_count <= options.target_triangle_count,
        },
    })
}

fn validate(
    mesh: &IndexedTriangleMesh,
    options: MeshSimplificationOptions,
) -> Result<(), MeshSimplificationError> {
    if mesh.vertices.is_empty()
        || mesh.triangles.is_empty()
        || options.target_triangle_count == 0
        || (!options.maximum_error.is_finite() && options.maximum_error != f64::INFINITY)
        || options.maximum_error < 0.0
        || !options.weld_tolerance.is_finite()
        || options.weld_tolerance <= 0.0
        || !options.feature_angle_degrees.is_finite()
        || !(0.0..180.0).contains(&options.feature_angle_degrees)
        || options.maximum_collapses == 0
    {
        return Err(MeshSimplificationError::InvalidOptions);
    }
    if mesh
        .vertices
        .iter()
        .flatten()
        .any(|value| !value.is_finite())
        || mesh
            .triangles
            .iter()
            .flatten()
            .any(|index| *index >= mesh.vertices.len())
    {
        return Err(MeshSimplificationError::InvalidMesh);
    }
    Ok(())
}
