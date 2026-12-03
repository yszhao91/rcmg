//! 已验证公共BRep的无损Line/Plane编码；分配器仅负责外部稳定身份。

use alloc::{collections::BTreeSet, string::String};
use rcmg_topo::{BRepTopology, EdgeOrientation, FaceOrientation};

use super::{DirectBodySourceError as Error, index, types::*, validate};
use validate::point;

impl DirectBodySource {
    /// 导入能被原识别器证明为平面的Line拉伸边界；显式重建其参数域。
    /// 原输入保持不变，面/边/点数组不重排，返回表与输入槽位有本次确证对应。
    /// 与严格from_brep不同，此入口允许CurveExtrusion(Line)的等价解析规范化。
    pub fn from_planar_brep(
        topology: &BRepTopology,
        tolerance: f32,
        allocator: &mut impl FnMut() -> String,
    ) -> Result<Self, Error> {
        validate::tolerance(tolerance)?;
        topology
            .validate()
            .map_err(|_| Error::InvalidTopology("原BRep引用无效"))?;
        let mut candidate = topology.clone();
        super::canonical::planes(&mut candidate, tolerance)?;
        Self::from_brep(&candidate, tolerance, allocator)
    }
    /// 编码原公共BRep；不支持的曲线/曲面明确拒绝，不降级为渲染三角。
    /// 分配器必须返回全局不复用的ID；不得以可回退的文档计数器冒充此合同。
    pub fn from_brep(
        topology: &BRepTopology,
        tolerance: f32,
        allocator: &mut impl FnMut() -> String,
    ) -> Result<Self, Error> {
        validate::brep(topology, tolerance)?;
        let ownership =
            rcmg_topo::exact_validation::infer_exact_brep_roots(topology).map_err(Error::Roots)?;
        tables(
            topology,
            tolerance,
            ownership.roots(),
            allocator,
            None,
            false,
        )
    }

    /// 编码显式拥有的散点/散边/面/壳/实体，仍通过唯一Line/Plane与严格几何准入。
    pub fn from_brep_with_roots(
        topology: &BRepTopology,
        tolerance: f32,
        roots: &[rcmg_topo::ExactTopologyEntity],
        allocator: &mut impl FnMut() -> String,
    ) -> Result<Self, Error> {
        let ownership = super::roots::explicit_ownership(topology, Some(roots))?;
        validate::with_roots(topology, tolerance, &ownership)?;
        tables(topology, tolerance, roots, allocator, None, false)
    }
}

pub(super) fn tables(
    topology: &BRepTopology,
    tolerance: f32,
    roots: &[rcmg_topo::ExactTopologyEntity],
    allocator: &mut impl FnMut() -> String,
    previous: Option<&DirectBodySource>,
    analytic: bool,
) -> Result<DirectBodySource, Error> {
    let mut used = BTreeSet::new();
    let vertices = index::allocate(topology.vertices.len(), allocator, &mut used)?;
    let edges = index::allocate(topology.edges.len(), allocator, &mut used)?;
    let loops = index::allocate(topology.loops.len(), allocator, &mut used)?;
    let faces = index::allocate(topology.faces.len(), allocator, &mut used)?;
    let shells = index::allocate(topology.shells.len(), allocator, &mut used)?;
    let solids = index::allocate(topology.solids.len(), allocator, &mut used)?;
    let mut supports = super::analytic::Supports::new(previous);
    let mut source = DirectBodySource {
        version: if analytic {
            ANALYTIC_DIRECT_BODY_SOURCE_VERSION
        } else {
            DIRECT_BODY_SOURCE_VERSION
        },
        tolerance,
        vertices: topology
            .vertices
            .iter()
            .enumerate()
            .map(|(at, vertex)| DirectBodyVertex {
                id: vertices[at].clone(),
                position: point(vertex.point),
                tolerance: vertex.tolerance,
            })
            .collect(),
        edges: topology
            .edges
            .iter()
            .enumerate()
            .map(|(at, edge)| {
                Ok(DirectBodyEdge {
                    id: edges[at].clone(),
                    start_vertex: vertices[edge.start_vertex.0].clone(),
                    end_vertex: vertices[edge.end_vertex.0].clone(),
                    geometry: supports.edge(&edge.curve, allocator, &mut used)?,
                    parameter_range: [edge.parameter_range.0, edge.parameter_range.1],
                    degenerate: edge.degenerate,
                })
            })
            .collect::<Result<_, Error>>()?,
        loops: topology
            .loops
            .iter()
            .enumerate()
            .map(|(at, item)| DirectBodyLoop {
                id: loops[at].clone(),
                is_outer: item.is_outer,
                edges: item
                    .edges
                    .iter()
                    .map(|edge| DirectBodyEdgeUse {
                        edge_id: edges[edge.edge_id.0].clone(),
                        reversed: edge.orientation == EdgeOrientation::Reversed,
                    })
                    .collect(),
            })
            .collect(),
        faces: topology
            .faces
            .iter()
            .enumerate()
            .map(|(at, item)| {
                Ok(DirectBodyFace {
                    id: faces[at].clone(),
                    surface: supports.face(&item.surface, allocator, &mut used)?,
                    outer_loop: loops[item.outer_loop.0].clone(),
                    inner_loops: item
                        .inner_loops
                        .iter()
                        .map(|id| loops[id.0].clone())
                        .collect(),
                    reversed: item.orientation == FaceOrientation::Reversed,
                })
            })
            .collect::<Result<_, Error>>()?,
        shells: topology
            .shells
            .iter()
            .enumerate()
            .map(|(at, item)| DirectBodyShell {
                id: shells[at].clone(),
                faces: item.faces.iter().map(|id| faces[id.0].clone()).collect(),
                closed: item.closed,
            })
            .collect(),
        solids: topology
            .solids
            .iter()
            .enumerate()
            .map(|(at, item)| DirectBodySolid {
                id: solids[at].clone(),
                outer_shell: shells[item.outer_shell.0].clone(),
                inner_shells: item
                    .inner_shells
                    .iter()
                    .map(|id| shells[id.0].clone())
                    .collect(),
            })
            .collect(),
        roots: None,
        analytic_curves: None,
        plane_supports: None,
        planar_vertex_parameters: None,
        planar_edge_parameters: None,
        pcurves: topology
            .pcurves
            .iter()
            .map(|item| {
                Ok(DirectBodyPCurve {
                    face_id: faces[item.face_id.0].clone(),
                    loop_id: loops[item.loop_id.0].clone(),
                    edge_index: item.edge_index,
                    edge_id: edges[item.edge_id.0].clone(),
                    geometry: super::analytic::encode::pcurve(topology, item, tolerance)?,
                    parameter_range: [item.parameter_range.0, item.parameter_range.1],
                })
            })
            .collect::<Result<_, Error>>()?,
    };
    source.roots = Some(super::roots::stable(&source, roots)?);
    source.analytic_curves = analytic.then(|| supports.finish());
    Ok(source)
}
