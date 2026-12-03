//! 精确 B-Rep 的格式无关健康诊断。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_topo::{BRepTopology, EdgeOrientation, SurfaceGeometry, evaluate_curve};

/// 精确曲线表示的稳定分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactCurveKind {
    /// NURBS 曲线。
    Nurbs,
    /// 直线。
    Line,
    /// 旧式 XY 平面圆弧。
    Arc,
    /// 任意平面有向圆弧。
    CircularArc,
    /// 扫掠轨迹。
    SweepRail,
    /// 放样轨迹。
    LoftRail,
}

/// 精确曲面的稳定分类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceKind {
    /// 偏置曲面。
    Offset,
    /// NURBS 曲面。
    Nurbs,
    /// 有理三角 Bé塞尔曲面。
    RationalTriangularBezier,
    /// 平面曲面或平面中性几何。
    Plane,
    /// 圆柱曲面。
    Cylinder,
    /// 球面。
    Sphere,
    /// 圆锥曲面。
    Cone,
    /// 圆环曲面。
    Torus,
    /// 旋转曲面。
    Revolution,
    /// 放样曲面。
    Loft,
    /// 拉伸曲面。
    Extrusion,
    /// 直纹曲面。
    Ruled,
    /// 曲线驱动的拉伸曲面。
    CurveExtrusion,
    /// 曲线驱动的旋转曲面。
    CurveRevolution,
    /// 曲线驱动的扫掠曲面。
    CurveSweep,
    /// 曲线驱动的放样曲面。
    CurveLoft,
}

/// 某类权威曲面的数量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactSurfaceCount {
    /// 返回元素、定义或内核的语义类别。
    pub kind: ExactSurfaceKind,
    /// 该类别的元素数量。
    pub count: usize,
}

/// 一份不修改输入拓扑的权威健康报告。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactBRepDiagnostics {
    /// 拓扑引用与结构是否合法。
    pub topology_valid: bool,
    /// 拓扑是否满足实体使用条件。
    pub solid_ready: bool,
    /// 所有有向边是否具备参数曲线。
    pub parameterization_complete: bool,
    /// 顶点数量。
    pub vertex_count: usize,
    /// 边数量。
    pub edge_count: usize,
    /// 环数量。
    pub loop_count: usize,
    /// 面数量。
    pub face_count: usize,
    /// 壳数量。
    pub shell_count: usize,
    /// 实体数量。
    pub solid_count: usize,
    /// 闭合壳数量。
    pub closed_shell_count: usize,
    /// 开放壳数量。
    pub open_shell_count: usize,
    /// 无效拓扑引用数量。
    pub invalid_reference_count: usize,
    /// 拓扑键与对象标识不一致的数量。
    pub id_mismatch_count: usize,
    /// 不连续或未闭合的环数量。
    pub broken_loop_count: usize,
    /// 缺失参数曲线的有向边数量。
    pub missing_pcurve_count: usize,
    /// 仅被一个面使用的边索引。
    pub boundary_edges: Vec<usize>,
    /// 被两个以上面使用的非流形边索引。
    pub non_manifold_edges: Vec<usize>,
    /// 未被任何环引用的边索引。
    pub unreferenced_edges: Vec<usize>,
    /// 退化边索引。
    pub degenerate_edges: Vec<usize>,
    /// 未被任何壳引用的面索引。
    pub unreferenced_faces: Vec<usize>,
    /// 按曲面类别统计的数量。
    pub surface_counts: Vec<ExactSurfaceCount>,
}

/// 诊断输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBRepDiagnosticsError {
    /// 容差不是有限正数。
    InvalidTolerance,
}

/// 检查 ID、引用、环连续性、流形边、参数曲线和实体闭合条件。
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
    for (index, edge) in topology.edges.iter().enumerate() {
        id_mismatch_count += usize::from(edge.id.0 != index);
        let Some(start) = topology.vertices.get(edge.start_vertex.0) else {
            invalid_reference_count += 1;
            continue;
        };
        let Some(end) = topology.vertices.get(edge.end_vertex.0) else {
            invalid_reference_count += 1;
            continue;
        };
        let range = edge.parameter_range;
        let range_valid =
            range.0.is_finite() && range.1.is_finite() && (range.1 - range.0).abs() > tolerance;
        let midpoint = range_valid.then(|| evaluate_curve(&edge.curve, (range.0 + range.1) * 0.5));
        let collapsed = (start.point - end.point).length() <= tolerance
            && midpoint
                .is_none_or(|point| !finite(point) || (point - start.point).length() <= tolerance);
        if collapsed
            || !range.0.is_finite()
            || !range.1.is_finite()
            || (range.1 - range.0).abs() <= tolerance
        {
            degenerate_edges.push(index);
        }
    }
    for (index, vertex) in topology.vertices.iter().enumerate() {
        id_mismatch_count += usize::from(vertex.id.0 != index);
    }

    let mut edge_incidence = vec![0usize; topology.edges.len()];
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
                edge_incidence[occurrence.edge_id.0] += 1;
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

    let boundary_edges = indices_where(&edge_incidence, |count| count == 1);
    let non_manifold_edges = indices_where(&edge_incidence, |count| count > 2);
    let unreferenced_edges = indices_where(&edge_incidence, |count| count == 0);
    let unreferenced_faces = indices_where(&face_incidence, |count| count == 0);
    let closed_shell_count = topology.shells.iter().filter(|shell| shell.closed).count();
    let open_shell_count = topology.shells.len() - closed_shell_count;
    let topology_valid = invalid_reference_count == 0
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

pub(crate) fn surface_kind(surface: &SurfaceGeometry) -> ExactSurfaceKind {
    match surface {
        SurfaceGeometry::Offset { .. } => ExactSurfaceKind::Offset,
        SurfaceGeometry::Nurbs(_) => ExactSurfaceKind::Nurbs,
        SurfaceGeometry::RationalTriangularBezier(_) => ExactSurfaceKind::RationalTriangularBezier,
        SurfaceGeometry::Plane(_) => ExactSurfaceKind::Plane,
        SurfaceGeometry::Cylinder(_) => ExactSurfaceKind::Cylinder,
        SurfaceGeometry::Sphere(_) => ExactSurfaceKind::Sphere,
        SurfaceGeometry::Cone(_) => ExactSurfaceKind::Cone,
        SurfaceGeometry::Torus(_) => ExactSurfaceKind::Torus,
        SurfaceGeometry::Revolution(_) => ExactSurfaceKind::Revolution,
        SurfaceGeometry::Loft(_) => ExactSurfaceKind::Loft,
        SurfaceGeometry::Extrusion(_) => ExactSurfaceKind::Extrusion,
        SurfaceGeometry::Ruled(_) => ExactSurfaceKind::Ruled,
        SurfaceGeometry::CurveExtrusion { .. } => ExactSurfaceKind::CurveExtrusion,
        SurfaceGeometry::CurveRevolution { .. } => ExactSurfaceKind::CurveRevolution,
        SurfaceGeometry::CurveSweep { .. } => ExactSurfaceKind::CurveSweep,
        SurfaceGeometry::CurveLoft { .. } => ExactSurfaceKind::CurveLoft,
    }
}

pub(crate) fn curve_kind(curve: &rcmg_topo::CurveGeometry) -> ExactCurveKind {
    match curve {
        rcmg_topo::CurveGeometry::Nurbs(_) => ExactCurveKind::Nurbs,
        rcmg_topo::CurveGeometry::Line { .. } => ExactCurveKind::Line,
        rcmg_topo::CurveGeometry::Arc { .. } => ExactCurveKind::Arc,
        rcmg_topo::CurveGeometry::CircularArc { .. } => ExactCurveKind::CircularArc,
        rcmg_topo::CurveGeometry::SweepRail { .. } => ExactCurveKind::SweepRail,
        rcmg_topo::CurveGeometry::LoftRail { .. } => ExactCurveKind::LoftRail,
    }
}
