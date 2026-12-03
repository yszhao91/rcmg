//! 单个裁剪面的封闭 B-Rep 加厚。

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use rcmg_topo::{
    BRepPCurve, BRepTopology, EdgeId, FaceId, FaceOrientation, OrientedEdge, ShellId, VertexId,
};

use crate::{
    exact_brep_sewing::{ExactBRepSewingInput, ExactBRepSewingOptions, sew_brep_faces},
    exact_surface_offset::{ExactSurfaceOffsetOptions, offset_brep_faces},
};

mod side_face;

/// 曲面加厚参数。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceThickenOptions {
    /// 加厚或抽壳厚度。
    pub thickness: f32,
    /// 是否沿曲面两侧对称加厚。
    pub symmetric: bool,
    /// 几何计算容差。
    pub tolerance: f32,
    /// 自适应细分的最大深度。
    pub max_depth: u8,
}

/// 曲面加厚结果元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceThickenElement {
    /// 边子形状或结果元素。
    Edge(EdgeId),
    /// 面子形状或结果元素。
    Face(FaceId),
    /// 壳子形状、抽壳特征或结果元素。
    Shell(ShellId),
    /// 实体子形状或结果元素。
    Solid(usize),
}

/// 曲面加厚稳定来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceThickenProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: ExactSurfaceThickenElement,
}

/// 曲面加厚结果。
#[derive(Debug, Clone)]
pub struct ExactSurfaceThickenResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<ExactSurfaceThickenProvenance>,
    /// 结果壳的标识符。
    pub shell: ShellId,
    /// 结果实体的索引。
    pub solid: usize,
}

/// 曲面加厚失败类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceThickenError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 引用的面不存在。
    MissingFace,
    /// 封口面构造失败。
    CapBuildFailed,
    /// 封口拓扑与侧壁不兼容。
    IncompatibleCapTopology,
    /// 操作缺少所需拓扑。
    MissingTopology,
    /// 曲面参数范围退化。
    DegenerateParameterRange,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl core::fmt::Display for ExactSurfaceThickenError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "曲面加厚输入无效",
            Self::MissingFace => "曲面加厚目标面不存在",
            Self::CapBuildFailed => "曲面加厚内外盖面构造失败",
            Self::IncompatibleCapTopology => "曲面加厚内外盖面边界拓扑不一致",
            Self::MissingTopology => "曲面加厚边界拓扑引用不完整",
            Self::DegenerateParameterRange => "曲面加厚边界曲线参数域退化",
            Self::InvalidResult => "曲面加厚未形成有效闭合 B-Rep",
        })
    }
}

/// 将单个稳定裁剪面加厚为闭合实体。
pub fn thicken_face(
    source_name: &str,
    source: &BRepTopology,
    face_id: FaceId,
    options: ExactSurfaceThickenOptions,
) -> Result<ExactSurfaceThickenResult, ExactSurfaceThickenError> {
    if source.validate().is_err()
        || source_name.trim().is_empty()
        || !options.thickness.is_finite()
        || options.thickness <= 0.0
        || !options.tolerance.is_finite()
        || options.tolerance <= 0.0
        || options.thickness <= options.tolerance
    {
        return Err(ExactSurfaceThickenError::InvalidInput);
    }
    source
        .get_face(face_id)
        .ok_or(ExactSurfaceThickenError::MissingFace)?;
    let distances = if options.symmetric {
        (-options.thickness * 0.5, options.thickness * 0.5)
    } else {
        (0.0, options.thickness)
    };
    let inner_cap = build_cap(source_name, source, face_id, distances.0, options)?;
    let outer_cap = build_cap(source_name, source, face_id, distances.1, options)?;
    let mut topology = BRepTopology::new();
    let inner_face = append_face(&inner_cap, FaceId(0), &mut topology)?;
    let outer_face = append_face(&outer_cap, FaceId(0), &mut topology)?;
    topology.faces[inner_face.0].orientation = reverse(topology.faces[inner_face.0].orientation);
    let mut provenance = vec![
        ExactSurfaceThickenProvenance {
            source_name: format!("{source_name}/face/{}", face_id.0),
            role: "thicken_inner_cap".to_string(),
            element: ExactSurfaceThickenElement::Face(inner_face),
        },
        ExactSurfaceThickenProvenance {
            source_name: format!("{source_name}/face/{}", face_id.0),
            role: "thicken_outer_cap".to_string(),
            element: ExactSurfaceThickenElement::Face(outer_face),
        },
    ];
    record_cap_edges(
        source_name,
        face_id,
        "thicken_inner_boundary",
        inner_face,
        &topology,
        &mut provenance,
    )?;
    record_cap_edges(
        source_name,
        face_id,
        "thicken_outer_boundary",
        outer_face,
        &topology,
        &mut provenance,
    )?;
    let mut connector_edges = BTreeMap::new();
    let inner_loops = face_loops(&topology, inner_face)?;
    let outer_loops = face_loops(&topology, outer_face)?;
    if inner_loops.len() != outer_loops.len() {
        return Err(ExactSurfaceThickenError::IncompatibleCapTopology);
    }
    let mut side_faces = Vec::new();
    for (loop_index, (inner_loop_id, outer_loop_id)) in
        inner_loops.into_iter().zip(outer_loops).enumerate()
    {
        let inner_loop = topology
            .get_loop(inner_loop_id)
            .cloned()
            .ok_or(ExactSurfaceThickenError::MissingTopology)?;
        let outer_loop = topology
            .get_loop(outer_loop_id)
            .cloned()
            .ok_or(ExactSurfaceThickenError::MissingTopology)?;
        if inner_loop.edges.len() != outer_loop.edges.len() {
            return Err(ExactSurfaceThickenError::IncompatibleCapTopology);
        }
        for edge_index in 0..inner_loop.edges.len() {
            let face = side_face::build(
                side_face::Request {
                    source_name,
                    source_face: face_id,
                    loop_index,
                    edge_index,
                    inner_use: &inner_loop.edges[edge_index],
                    outer_use: &outer_loop.edges[edge_index],
                    tolerance: options.tolerance,
                },
                &mut topology,
                &mut connector_edges,
                &mut provenance,
            )?;
            side_faces.push(face);
        }
    }
    let shell = topology.add_shell(true);
    topology.shells[shell.0].add_face(inner_face);
    topology.shells[shell.0].add_face(outer_face);
    for face in side_faces {
        topology.shells[shell.0].add_face(face);
    }
    let solid = topology.add_solid(shell);
    provenance.push(ExactSurfaceThickenProvenance {
        source_name: format!("{source_name}/face/{}", face_id.0),
        role: "thickened_shell".to_string(),
        element: ExactSurfaceThickenElement::Shell(shell),
    });
    provenance.push(ExactSurfaceThickenProvenance {
        source_name: format!("{source_name}/face/{}", face_id.0),
        role: "thickened_solid".to_string(),
        element: ExactSurfaceThickenElement::Solid(solid),
    });
    topology
        .validate()
        .map_err(|_| ExactSurfaceThickenError::InvalidResult)?;
    Ok(ExactSurfaceThickenResult {
        topology,
        provenance,
        shell,
        solid,
    })
}

fn build_cap(
    source_name: &str,
    source: &BRepTopology,
    face_id: FaceId,
    distance: f32,
    options: ExactSurfaceThickenOptions,
) -> Result<BRepTopology, ExactSurfaceThickenError> {
    if distance.abs() <= f32::EPSILON {
        return sew_brep_faces(
            &[ExactBRepSewingInput {
                source_name,
                topology: source,
                faces: vec![face_id],
            }],
            ExactBRepSewingOptions {
                tolerance: options.tolerance,
                require_closed: false,
                create_solids: false,
            },
        )
        .map(|result| result.topology)
        .map_err(|_| ExactSurfaceThickenError::CapBuildFailed);
    }
    offset_brep_faces(
        source_name,
        source,
        &[face_id],
        ExactSurfaceOffsetOptions {
            distance,
            tolerance: options.tolerance,
            max_depth: options.max_depth,
        },
    )
    .map(|result| result.topology)
    .map_err(|_| ExactSurfaceThickenError::CapBuildFailed)
}

fn append_face(
    source: &BRepTopology,
    source_face_id: FaceId,
    target: &mut BRepTopology,
) -> Result<FaceId, ExactSurfaceThickenError> {
    let source_face = source
        .get_face(source_face_id)
        .cloned()
        .ok_or(ExactSurfaceThickenError::MissingTopology)?;
    let vertex_offset = target.vertices.len();
    for vertex in &source.vertices {
        let id = target.add_vertex(vertex.point);
        target.vertices[id.0].tolerance = vertex.tolerance;
    }
    let edge_offset = target.edges.len();
    for edge in &source.edges {
        let id = target.add_edge(
            VertexId(edge.start_vertex.0 + vertex_offset),
            VertexId(edge.end_vertex.0 + vertex_offset),
            edge.curve.clone(),
            edge.parameter_range,
        );
        target.edges[id.0].degenerate = edge.degenerate;
    }
    let loop_offset = target.loops.len();
    for source_loop in &source.loops {
        let loop_id = target.add_loop(source_loop.is_outer);
        for edge in &source_loop.edges {
            target.loops[loop_id.0].add_edge(OrientedEdge {
                edge_id: EdgeId(edge.edge_id.0 + edge_offset),
                orientation: edge.orientation,
            });
        }
    }
    let face = target.add_face(
        source_face.surface,
        rcmg_topo::LoopId(source_face.outer_loop.0 + loop_offset),
    );
    target.faces[face.0].inner_loops = source_face
        .inner_loops
        .iter()
        .map(|id| rcmg_topo::LoopId(id.0 + loop_offset))
        .collect();
    target.faces[face.0].orientation = source_face.orientation;
    for pcurve in &source.pcurves {
        if pcurve.face_id == source_face_id {
            target.add_pcurve(BRepPCurve {
                face_id: face,
                loop_id: rcmg_topo::LoopId(pcurve.loop_id.0 + loop_offset),
                edge_index: pcurve.edge_index,
                edge_id: EdgeId(pcurve.edge_id.0 + edge_offset),
                curve: pcurve.curve.clone(),
                parameter_range: pcurve.parameter_range,
            });
        }
    }
    Ok(face)
}

fn record_cap_edges(
    source_name: &str,
    source_face: FaceId,
    role: &str,
    face_id: FaceId,
    topology: &BRepTopology,
    provenance: &mut Vec<ExactSurfaceThickenProvenance>,
) -> Result<(), ExactSurfaceThickenError> {
    let mut recorded = BTreeMap::<usize, ()>::new();
    for (loop_index, loop_id) in face_loops(topology, face_id)?.into_iter().enumerate() {
        let loop_item = topology
            .get_loop(loop_id)
            .ok_or(ExactSurfaceThickenError::MissingTopology)?;
        for (edge_index, edge) in loop_item.edges.iter().enumerate() {
            if recorded.insert(edge.edge_id.0, ()).is_none() {
                provenance.push(ExactSurfaceThickenProvenance {
                    source_name: format!(
                        "{source_name}/face/{}/cap/{role}/{loop_index}/{edge_index}",
                        source_face.0,
                    ),
                    role: role.to_string(),
                    element: ExactSurfaceThickenElement::Edge(edge.edge_id),
                });
            }
        }
    }
    Ok(())
}

fn face_loops(
    topology: &BRepTopology,
    face_id: FaceId,
) -> Result<Vec<rcmg_topo::LoopId>, ExactSurfaceThickenError> {
    let face = topology
        .get_face(face_id)
        .ok_or(ExactSurfaceThickenError::MissingTopology)?;
    let mut result = Vec::with_capacity(face.inner_loops.len() + 1);
    result.push(face.outer_loop);
    result.extend_from_slice(&face.inner_loops);
    Ok(result)
}

fn reverse(value: FaceOrientation) -> FaceOrientation {
    match value {
        FaceOrientation::Forward => FaceOrientation::Reversed,
        FaceOrientation::Reversed => FaceOrientation::Forward,
    }
}
