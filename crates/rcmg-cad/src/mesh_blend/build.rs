//! 语义面收缩、过渡条带和端部封口重建。

use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use rcmg_core::XYZ;

use super::math::{ArcBoundary, arc_point, cross, dot, orient, solve_offsets, unit};
use super::types::{
    MeshBlendEdge, MeshBlendError, MeshBlendParams, MeshBlendProfile, MeshBlendResult,
    MeshBlendSemanticFace,
};

#[derive(Clone, Copy)]
struct SegmentFrame {
    edge: [usize; 2],
    side_a: XYZ<f32>,
    side_b: XYZ<f32>,
}

struct ProfileBuildContext<'a> {
    edge: &'a MeshBlendEdge,
    vertices: &'a [XYZ<f32>],
    replacement: &'a BTreeMap<(usize, usize), usize>,
    output: &'a mut Vec<XYZ<f32>>,
    cache: &'a mut BTreeMap<(usize, usize), usize>,
    params: &'a MeshBlendParams,
}

/// 对流形三角实体的一组逻辑边链执行圆角或倒角。
pub fn blend_mesh_edges(
    vertices: &[XYZ<f32>],
    faces: &[[usize; 3]],
    semantic_faces: &[MeshBlendSemanticFace],
    selected_edges: &[MeshBlendEdge],
    params: &MeshBlendParams,
) -> Result<MeshBlendResult, MeshBlendError> {
    validate(vertices, faces, semantic_faces, selected_edges, params)?;
    let mut constraints = BTreeMap::<(usize, usize), Vec<(XYZ<f32>, f32)>>::new();
    let mut frames = Vec::<Vec<SegmentFrame>>::new();
    for edge in selected_edges {
        let mut edge_frames = Vec::new();
        for &segment in &edge.segments {
            let side_a = inward(
                vertices,
                faces,
                &semantic_faces[edge.adjacent_faces[0]],
                segment,
                params.tolerance,
            )?;
            let side_b = inward(
                vertices,
                faces,
                &semantic_faces[edge.adjacent_faces[1]],
                segment,
                params.tolerance,
            )?;
            let (trim_a, trim_b) = trims(params.profile, side_a, side_b, params.tolerance)?;
            for vertex in segment {
                constraints
                    .entry((edge.adjacent_faces[0], vertex))
                    .or_default()
                    .push((side_a, trim_a));
                constraints
                    .entry((edge.adjacent_faces[1], vertex))
                    .or_default()
                    .push((side_b, trim_b));
            }
            edge_frames.push(SegmentFrame {
                edge: segment,
                side_a,
                side_b,
            });
        }
        frames.push(edge_frames);
    }

    let mut output_vertices = vertices.to_vec();
    let mut replacement = BTreeMap::<(usize, usize), usize>::new();
    for (key, equations) in &constraints {
        let delta =
            solve_offsets(equations, params.tolerance).ok_or(MeshBlendError::OffsetDegenerate)?;
        let index = output_vertices.len();
        output_vertices.push(vertices[key.1] + delta);
        replacement.insert(*key, index);
    }

    let triangle_groups = triangle_groups(faces.len(), semantic_faces)?;
    let mut output_faces = faces
        .iter()
        .enumerate()
        .filter_map(|(index, face)| {
            let group = triangle_groups[index]?;
            let rewritten =
                face.map(|vertex| replacement.get(&(group, vertex)).copied().unwrap_or(vertex));
            nondegenerate(rewritten, &output_vertices, params.tolerance).then_some(rewritten)
        })
        .collect::<Vec<_>>();
    let original_count = output_faces.len();

    for (edge_index, edge) in selected_edges.iter().enumerate() {
        let profile_steps = match params.profile {
            MeshBlendProfile::Chamfer { .. } => 1,
            MeshBlendProfile::Fillet { segments, .. } => segments,
        };
        let mut profile_cache = BTreeMap::<(usize, usize), usize>::new();
        let mut context = ProfileBuildContext {
            edge,
            vertices,
            replacement: &replacement,
            output: &mut output_vertices,
            cache: &mut profile_cache,
            params,
        };
        for frame in &frames[edge_index] {
            let direction = unit(
                vertices[frame.edge[1]] - vertices[frame.edge[0]],
                params.tolerance,
            )
            .ok_or(MeshBlendError::OffsetDegenerate)?;
            let desired = unit((frame.side_a + frame.side_b) * -1.0, params.tolerance)
                .unwrap_or(cross(direction, frame.side_a));
            for step in 0..profile_steps {
                let row_a = profile_vertex(step, profile_steps, frame, &mut context)?;
                let row_b = profile_vertex(step + 1, profile_steps, frame, &mut context)?;
                output_faces.push(orient(
                    [row_a[0], row_a[1], row_b[1]],
                    context.output,
                    desired,
                ));
                output_faces.push(orient(
                    [row_a[0], row_b[1], row_b[0]],
                    context.output,
                    desired,
                ));
            }
        }
        if !edge.closed {
            cap_ends(
                profile_steps,
                &frames[edge_index],
                &mut output_faces,
                &mut context,
            )?;
        }
    }
    Ok(MeshBlendResult {
        vertices: output_vertices,
        blend_triangle_count: output_faces.len() - original_count,
        faces: output_faces,
    })
}

fn validate(
    vertices: &[XYZ<f32>],
    faces: &[[usize; 3]],
    semantic: &[MeshBlendSemanticFace],
    edges: &[MeshBlendEdge],
    params: &MeshBlendParams,
) -> Result<(), MeshBlendError> {
    if vertices.is_empty()
        || faces.is_empty()
        || edges.is_empty()
        || !params.tolerance.is_finite()
        || params.tolerance <= 0.0
    {
        return Err(MeshBlendError::InvalidParameter);
    }
    match params.profile {
        MeshBlendProfile::Chamfer {
            distance_a,
            distance_b,
        } if distance_a > 0.0
            && distance_b > 0.0
            && distance_a.is_finite()
            && distance_b.is_finite() => {}
        MeshBlendProfile::Fillet { radius, segments }
            if radius > 0.0 && radius.is_finite() && (2..=128).contains(&segments) => {}
        _ => return Err(MeshBlendError::InvalidParameter),
    }
    if faces.iter().flatten().any(|index| *index >= vertices.len())
        || semantic
            .iter()
            .flat_map(|face| &face.triangles)
            .any(|index| *index >= faces.len())
    {
        return Err(MeshBlendError::InvalidReference);
    }
    if edges.iter().any(|edge| {
        edge.segments.is_empty()
            || edge.adjacent_faces[0] == edge.adjacent_faces[1]
            || edge
                .adjacent_faces
                .iter()
                .any(|index| *index >= semantic.len())
            || edge
                .segments
                .iter()
                .flatten()
                .any(|index| *index >= vertices.len())
    }) {
        return Err(MeshBlendError::InvalidReference);
    }
    Ok(())
}

fn triangle_groups(
    count: usize,
    semantic: &[MeshBlendSemanticFace],
) -> Result<Vec<Option<usize>>, MeshBlendError> {
    let mut groups = vec![None; count];
    for (group, face) in semantic.iter().enumerate() {
        for &triangle in &face.triangles {
            if groups[triangle].replace(group).is_some() {
                return Err(MeshBlendError::InvalidReference);
            }
        }
    }
    Ok(groups)
}

fn inward(
    vertices: &[XYZ<f32>],
    faces: &[[usize; 3]],
    group: &MeshBlendSemanticFace,
    edge: [usize; 2],
    tolerance: f32,
) -> Result<XYZ<f32>, MeshBlendError> {
    let triangle = group
        .triangles
        .iter()
        .find_map(|index| {
            let face = faces[*index];
            (face.contains(&edge[0]) && face.contains(&edge[1])).then_some(face)
        })
        .ok_or(MeshBlendError::NonManifoldSelection)?;
    let third = triangle
        .into_iter()
        .find(|vertex| !edge.contains(vertex))
        .ok_or(MeshBlendError::OffsetDegenerate)?;
    let origin = vertices[edge[0]];
    let direction =
        unit(vertices[edge[1]] - origin, tolerance).ok_or(MeshBlendError::OffsetDegenerate)?;
    unit(
        (vertices[third] - origin) - direction * dot(vertices[third] - origin, direction),
        tolerance,
    )
    .ok_or(MeshBlendError::OffsetDegenerate)
}

fn trims(
    profile: MeshBlendProfile,
    side_a: XYZ<f32>,
    side_b: XYZ<f32>,
    tolerance: f32,
) -> Result<(f32, f32), MeshBlendError> {
    match profile {
        MeshBlendProfile::Chamfer {
            distance_a,
            distance_b,
        } => Ok((distance_a, distance_b)),
        MeshBlendProfile::Fillet { radius, .. } => {
            let angle = dot(side_a, side_b).clamp(-1.0, 1.0).acos();
            let tangent = (angle * 0.5).tan();
            if tangent.abs() <= tolerance {
                Err(MeshBlendError::OffsetDegenerate)
            } else {
                let trim = radius / tangent;
                Ok((trim, trim))
            }
        }
    }
}

fn profile_vertex(
    step: usize,
    steps: usize,
    frame: &SegmentFrame,
    context: &mut ProfileBuildContext<'_>,
) -> Result<[usize; 2], MeshBlendError> {
    let mut result = [0; 2];
    for (endpoint, result_index) in result.iter_mut().enumerate() {
        let vertex = frame.edge[endpoint];
        *result_index = if step == 0 {
            context.replacement[&(context.edge.adjacent_faces[0], vertex)]
        } else if step == steps {
            context.replacement[&(context.edge.adjacent_faces[1], vertex)]
        } else if let Some(index) = context.cache.get(&(vertex, step)) {
            *index
        } else {
            let side_a =
                context.output[context.replacement[&(context.edge.adjacent_faces[0], vertex)]];
            let side_b =
                context.output[context.replacement[&(context.edge.adjacent_faces[1], vertex)]];
            let MeshBlendProfile::Fillet { radius, .. } = context.params.profile else {
                return Err(MeshBlendError::InvalidParameter);
            };
            let point = arc_point(
                ArcBoundary {
                    origin: context.vertices[vertex],
                    side_a,
                    side_b,
                    direction_a: frame.side_a,
                    direction_b: frame.side_b,
                    radius,
                },
                step as f32 / steps as f32,
                context.params.tolerance,
            )
            .ok_or(MeshBlendError::OffsetDegenerate)?;
            let index = context.output.len();
            context.output.push(point);
            context.cache.insert((vertex, step), index);
            index
        };
    }
    Ok(result)
}

fn cap_ends(
    steps: usize,
    frames: &[SegmentFrame],
    faces: &mut Vec<[usize; 3]>,
    context: &mut ProfileBuildContext<'_>,
) -> Result<(), MeshBlendError> {
    let Some(first) = frames.first() else {
        return Ok(());
    };
    let Some(last) = frames.last() else {
        return Ok(());
    };
    for (frame, endpoint, sign) in [(first, 0, -1.0), (last, 1, 1.0)] {
        let original = frame.edge[endpoint];
        let edge_direction = unit(
            context.vertices[frame.edge[1]] - context.vertices[frame.edge[0]],
            context.params.tolerance,
        )
        .ok_or(MeshBlendError::OffsetDegenerate)?
            * sign;
        for step in 0..steps {
            let left = profile_vertex(step, steps, frame, context)?[endpoint];
            let right = profile_vertex(step + 1, steps, frame, context)?[endpoint];
            faces.push(orient(
                [original, left, right],
                context.output,
                edge_direction,
            ));
        }
    }
    Ok(())
}

fn nondegenerate(face: [usize; 3], vertices: &[XYZ<f32>], tolerance: f32) -> bool {
    let normal = cross(
        vertices[face[1]] - vertices[face[0]],
        vertices[face[2]] - vertices[face[0]],
    );
    dot(normal, normal).sqrt() > tolerance * tolerance
}
