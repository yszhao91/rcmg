//! 原基础结构健康扫描；完整实体/曲面证明仍由各原Owner审核。
use super::*;
use crate::{BRepTopology, EdgeOrientation, evaluate_curve};
use alloc::{vec, vec::Vec};

/// 基础ID/引用/环/关联摘要，边使用直接复用原Topo索引，不生成第二套径向分类。
/// tolerance只用于世界坐标疑似短边检查；原生参数仅检查有限非零，不当作m比较。
pub fn diagnose_exact_brep(
    topology: &BRepTopology,
    tolerance: f32,
) -> Result<ExactBRepDiagnostics, ExactBRepDiagnosticsError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactBRepDiagnosticsError::InvalidTolerance);
    }
    let mut invalid_reference_count = 0;
    let mut id_mismatch_count = 0;
    let mut degenerate_edges = Vec::new();
    let mut declared_degenerate_edges = Vec::new();
    for (index, edge) in topology.edges.iter().enumerate() {
        id_mismatch_count += usize::from(edge.id.0 != index);
        if edge.degenerate {
            declared_degenerate_edges.push(index);
        }
        let Some(start) = topology.vertices.get(edge.start_vertex.0) else {
            invalid_reference_count += 1;
            continue;
        };
        let Some(end) = topology.vertices.get(edge.end_vertex.0) else {
            invalid_reference_count += 1;
            continue;
        };
        let range = edge.parameter_range;
        let range_valid = range.0.is_finite() && range.1.is_finite() && range.0 != range.1;
        if !range_valid || !finite(start.point) || !finite(end.point) {
            degenerate_edges.push(index);
            continue;
        }
        // 显式退化是前序Owner的数据合同；普通闭圆不能只凭首尾同点进入此分支。
        if edge.degenerate {
            continue;
        }
        let midpoint = evaluate_curve(
            &edge.curve,
            ((f64::from(range.0) + f64::from(range.1)) * 0.5) as f32,
        );
        let collapsed = (start.point - end.point).length() <= tolerance
            && (midpoint - start.point).length() <= tolerance;
        if collapsed || !finite(midpoint) {
            degenerate_edges.push(index);
        }
    }
    for (index, vertex) in topology.vertices.iter().enumerate() {
        id_mismatch_count += usize::from(vertex.id.0 != index);
    }

    let mut face_incidence = vec![0usize; topology.faces.len()];
    let mut broken_loop_count = 0;
    let mut missing_pcurve_count = 0;
    let mut surface_counts = Vec::new();
    for (face_index, face) in topology.faces.iter().enumerate() {
        id_mismatch_count += usize::from(face.id.0 != face_index);
        increment_surface(&mut surface_counts, surface_kind(&face.surface));
        let mut loops = Vec::with_capacity(1 + face.inner_loops.len());
        loops.push(face.outer_loop);
        loops.extend(face.inner_loops.iter().copied());
        for loop_id in loops {
            let Some(loop_item) = topology.loops.get(loop_id.0) else {
                invalid_reference_count += 1;
                continue;
            };
            if loop_item.edges.is_empty() {
                broken_loop_count += 1;
                continue;
            }
            let mut first_start = None;
            let mut previous_end = None;
            for (edge_index, occurrence) in loop_item.edges.iter().enumerate() {
                let Some(edge) = topology.edges.get(occurrence.edge_id.0) else {
                    invalid_reference_count += 1;
                    continue;
                };
                missing_pcurve_count +=
                    usize::from(topology.pcurve(face.id, loop_id, edge_index).is_none());
                let (start, end) = match occurrence.orientation {
                    EdgeOrientation::Forward => (edge.start_vertex, edge.end_vertex),
                    EdgeOrientation::Reversed => (edge.end_vertex, edge.start_vertex),
                };
                first_start.get_or_insert(start);
                if previous_end.is_some_and(|previous| previous != start) {
                    broken_loop_count += 1;
                }
                previous_end = Some(end);
            }
            if first_start.is_some() && previous_end != first_start {
                broken_loop_count += 1;
            }
        }
    }
    for (index, loop_item) in topology.loops.iter().enumerate() {
        id_mismatch_count += usize::from(loop_item.id.0 != index);
    }
    for (index, shell) in topology.shells.iter().enumerate() {
        id_mismatch_count += usize::from(shell.id.0 != index);
        for face in &shell.faces {
            if let Some(count) = face_incidence.get_mut(face.0) {
                *count += 1;
            } else {
                invalid_reference_count += 1;
            }
        }
    }
    for solid in &topology.solids {
        invalid_reference_count += usize::from(topology.shells.get(solid.outer_shell.0).is_none());
        invalid_reference_count += solid
            .inner_shells
            .iter()
            .filter(|shell| topology.shells.get(shell.0).is_none())
            .count();
    }

    let uses = super::super::edge_uses::edge_uses(topology);
    let index_complete = uses.is_some();
    let (mut boundary_edges, mut non_manifold_edges, mut unreferenced_edges) =
        (Vec::new(), Vec::new(), Vec::new());
    if let Some(uses) = uses {
        for (index, usage) in uses.iter().enumerate() {
            if usage.first.is_none() {
                unreferenced_edges.push(index);
            } else if !topology.edges[index].degenerate {
                if usage.second.is_none() {
                    boundary_edges.push(index);
                }
                if usage.extra {
                    non_manifold_edges.push(index);
                }
            }
        }
    }
    let unreferenced_faces = indices_where(&face_incidence, |count| count == 0);
    let closed_shell_count = topology.shells.iter().filter(|shell| shell.closed).count();
    let open_shell_count = topology.shells.len() - closed_shell_count;
    let topology_valid = index_complete
        && invalid_reference_count == 0
        && id_mismatch_count == 0
        && broken_loop_count == 0
        && non_manifold_edges.is_empty()
        && degenerate_edges.is_empty();
    let parameterization_complete = missing_pcurve_count == 0;
    let solid_ready = topology_valid
        && parameterization_complete
        && !topology.solids.is_empty()
        && boundary_edges.is_empty()
        && open_shell_count == 0;
    Ok(ExactBRepDiagnostics {
        topology_valid,
        solid_ready,
        parameterization_complete,
        vertex_count: topology.vertices.len(),
        edge_count: topology.edges.len(),
        loop_count: topology.loops.len(),
        face_count: topology.faces.len(),
        shell_count: topology.shells.len(),
        solid_count: topology.solids.len(),
        closed_shell_count,
        open_shell_count,
        invalid_reference_count,
        id_mismatch_count,
        broken_loop_count,
        missing_pcurve_count,
        boundary_edges,
        non_manifold_edges,
        unreferenced_edges,
        degenerate_edges,
        declared_degenerate_edges,
        unreferenced_faces,
        surface_counts,
    })
}

fn finite(point: rcmg_core::XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn indices_where(values: &[usize], predicate: impl Fn(usize) -> bool) -> Vec<usize> {
    values
        .iter()
        .enumerate()
        .filter_map(|(index, count)| predicate(*count).then_some(index))
        .collect()
}

fn increment_surface(counts: &mut Vec<ExactSurfaceCount>, kind: ExactSurfaceKind) {
    if let Some(entry) = counts.iter_mut().find(|entry| entry.kind == kind) {
        entry.count += 1;
    } else {
        counts.push(ExactSurfaceCount { kind, count: 1 });
    }
}
