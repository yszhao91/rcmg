//! 从同一次三角化的稀疏边身份投影显示来源；共线但不同作者边仍各自保留。
use super::{TessellatedBRepContours, TessellatedBoundarySpan, TessellatedTriangleBoundary};
use crate::tessellation::{TessellationError, TessellationOptions, tessellate_brep_with_boundary};
use crate::{BRepTopology, CurveGeometry, SurfaceGeometry};
use alloc::vec::Vec;
use rcmg_mesh::{MetricBoundary, PolygonBoundaryPolicy};

/// 以常规度量采样投影面与原生直边参数区间。
pub fn tessellate_brep_with_contours(
    brep: &BRepTopology,
    options: TessellationOptions,
) -> Result<TessellatedBRepContours, TessellationError> {
    tessellate_brep_with_contours_and_boundary::<MetricBoundary>(brep, options)
}

/// 复用所选策略的网格、拓扑边身份和绕序，只对平面直线环提供确定的原参数区间。
pub fn tessellate_brep_with_contours_and_boundary<P: PolygonBoundaryPolicy>(
    brep: &BRepTopology,
    options: TessellationOptions,
) -> Result<TessellatedBRepContours, TessellationError> {
    let mesh = tessellate_brep_with_boundary::<P>(brep, options)?;
    let eligible = eligible_faces(brep);
    let mut boundaries: Vec<_> = mesh
        .triangle_faces
        .iter()
        .map(|id| {
            eligible[id.0].then(|| TessellatedTriangleBoundary {
                sides: Default::default(),
            })
        })
        .collect();
    for source in &mesh.triangle_edge_sources {
        let Some(boundary) = &mut boundaries[source.triangle_index] else {
            continue;
        };
        let tri = mesh.triangles[source.triangle_index];
        let i = usize::from(source.side);
        let edge = &brep.edges[source.edge_id.0];
        let CurveGeometry::Line { start, end } = &edge.curve else {
            unreachable!()
        };
        // 来源身份由三角化直接给出；以扩宽的方向点积确定参数递增/递减。
        let wide = |v: rcmg_core::XYZ<f32>| {
            rcmg_core::XYZ::new(f64::from(v.x), f64::from(v.y), f64::from(v.z))
        };
        let direction = wide(mesh.vertices[tri[(i + 1) % 3]]) - wide(mesh.vertices[tri[i]]);
        let (a, b) = edge.parameter_range;
        let increasing = direction.dot(wide(*end) - wide(*start)) >= 0.;
        let parameter_range = if increasing == (b >= a) {
            (a, b)
        } else {
            (b, a)
        };
        boundary.sides[opposite_corner(i)].push(TessellatedBoundarySpan {
            edge: source.edge_id,
            parameter_range,
        });
    }
    Ok(TessellatedBRepContours { mesh, boundaries })
}

/// 显示专用的紧凑入口：每个三角仅一个字节，原身份和参数按需通过完整入口取得。
pub fn tessellate_brep_with_contour_masks<P: PolygonBoundaryPolicy>(
    brep: &BRepTopology,
    options: TessellationOptions,
) -> Result<(crate::tessellation::TessellatedBRep, Vec<u8>), TessellationError> {
    let mesh = tessellate_brep_with_boundary::<P>(brep, options)?;
    let eligible = eligible_faces(brep);
    let mut masks = alloc::vec![0;mesh.triangles.len()];
    for source in &mesh.triangle_edge_sources {
        if eligible[mesh.triangle_faces[source.triangle_index].0] {
            masks[source.triangle_index] |= 1 << opposite_corner(usize::from(source.side));
        }
    }
    Ok((mesh, masks))
}

// 输出侧与角点相对；来源侧 i 从角点 i 到 i+1。
fn opposite_corner(side: usize) -> usize {
    (side + 2) % 3
}

fn eligible_faces(brep: &BRepTopology) -> Vec<bool> {
    brep.faces
        .iter()
        .map(|face| {
            matches!(face.surface, SurfaceGeometry::Plane(_))
                && core::iter::once(face.outer_loop)
                    .chain(face.inner_loops.iter().copied())
                    .all(|id| {
                        brep.get_loop(id).is_some_and(|ring| {
                            ring.edges.iter().all(|entry| {
                                brep.get_edge(entry.edge_id).is_some_and(|edge| {
                                    !edge.degenerate
                                        && matches!(edge.curve, CurveGeometry::Line { .. })
                                })
                            })
                        })
                    })
        })
        .collect()
}
