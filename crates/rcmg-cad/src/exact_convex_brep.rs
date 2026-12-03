//! 标准 B-Rep 与凸平面实体半空间模型之间的严格双向适配。

extern crate alloc;

use alloc::{collections::BTreeMap, format, string::String, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceOrientation, OrientedEdge,
    SurfaceGeometry,
};

use crate::{
    ConvexPlanarLoop, ExactConvexError, ExactConvexFace, ExactConvexSolid, ExactPlane,
    ExactSewingError, ExactSewingFace, PlanarSplitError, sew_exact_faces,
};

/// 从凸实体重建标准 B-Rep 的结果。
#[derive(Debug, Clone)]
pub struct ConvexBRepResult {
    /// 重建后的闭合实体拓扑。
    pub topology: BRepTopology,
    /// 与拓扑面顺序一致的稳定来源集合。
    pub face_sources: Vec<Vec<String>>,
}

/// 从 B-Rep 提取精确凸 cell 复合体的资源预算。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactConvexCellOptions {
    /// 允许生成的最大凸单元数。
    pub maximum_cells: usize,
}

impl Default for ExactConvexCellOptions {
    fn default() -> Self {
        Self {
            maximum_cells: 4096,
        }
    }
}

/// 一个 B-Rep 中全部显式凸实体组成的精确并集。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactConvexCellSet {
    /// 分解得到的凸单元。
    pub cells: Vec<ExactConvexSolid>,
    /// 输入拓扑中的实体数量。
    pub source_solid_count: usize,
    /// `true` 表示 cell 与源 B-Rep 实体一一对应，没有近似分解。
    pub exact_union: bool,
}

/// B-Rep 与凸实体适配错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConvexBRepError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 输入没有实体。
    MissingSolid,
    /// 实体存在内壳或开放外壳。
    UnsupportedShell,
    /// 面含孔洞、非平面曲面或非直线边。
    UnsupportedFace {
        #[doc = "相关面的标识符。"]
        face: usize,
    },
    /// 拓扑引用越界或环为空。
    InvalidTopology,
    /// 平面构造失败。
    Plane(PlanarSplitError),
    /// 凸实体验证失败。
    Convex(ExactConvexError),
    /// 重建拓扑缝合失败。
    Sewing(ExactSewingError),
    /// 显式凸 cell 数超过调用方资源预算。
    CellLimitExceeded {
        #[doc = "请求生成的单元数量。"]
        requested: usize,
        #[doc = "允许的最大数量。"]
        maximum: usize,
    },
}

impl fmt::Display for ConvexBRepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTolerance => formatter.write_str("凸 B-Rep 适配容差必须是有限正数"),
            Self::MissingSolid => formatter.write_str("B-Rep 不包含实体"),
            Self::UnsupportedShell => formatter.write_str("凸精确布尔暂不接受开放壳或内壳"),
            Self::UnsupportedFace { face } => {
                write!(formatter, "B-Rep 面 {face} 不是无孔平面直线边面域")
            }
            Self::InvalidTopology => formatter.write_str("B-Rep 拓扑引用失效"),
            Self::Plane(error) => write!(formatter, "B-Rep 平面面域无效: {error}"),
            Self::Convex(error) => write!(formatter, "B-Rep 凸实体无效: {error}"),
            Self::Sewing(error) => write!(formatter, "凸实体拓扑缝合失败: {error}"),
            Self::CellLimitExceeded { requested, maximum } => {
                write!(formatter, "B-Rep 凸 cell 数 {requested} 超过上限 {maximum}")
            }
        }
    }
}

/// 把每个单外壳、无孔、全平面直线边实体转换为凸半空间实体。
pub fn convex_solids_from_brep(
    topology: &BRepTopology,
    source_prefix: &str,
    tolerance: f32,
) -> Result<Vec<ExactConvexSolid>, ConvexBRepError> {
    convex_cell_set_from_brep(
        topology,
        source_prefix,
        tolerance,
        ExactConvexCellOptions {
            maximum_cells: usize::MAX,
        },
    )
    .map(|result| result.cells)
}

/// 把显式多实体 B-Rep 解释为有预算约束的精确凸 cell 复合体。
///
/// 本函数不会把任意非凸单壳伪装成凸体；每个源实体都必须独立满足凸实体契约。
pub fn convex_cell_set_from_brep(
    topology: &BRepTopology,
    source_prefix: &str,
    tolerance: f32,
    options: ExactConvexCellOptions,
) -> Result<ExactConvexCellSet, ConvexBRepError> {
    validate_tolerance(tolerance)?;
    if topology.solids.is_empty() {
        return Err(ConvexBRepError::MissingSolid);
    }
    if topology.solids.len() > options.maximum_cells {
        return Err(ConvexBRepError::CellLimitExceeded {
            requested: topology.solids.len(),
            maximum: options.maximum_cells,
        });
    }
    let cells = topology
        .solids
        .iter()
        .map(|solid| {
            if !solid.inner_shells.is_empty() {
                return Err(ConvexBRepError::UnsupportedShell);
            }
            let shell = topology
                .shells
                .get(solid.outer_shell.0)
                .ok_or(ConvexBRepError::InvalidTopology)?;
            if !shell.closed {
                return Err(ConvexBRepError::UnsupportedShell);
            }
            let mut faces = Vec::with_capacity(shell.faces.len());
            for face_id in &shell.faces {
                let face = topology
                    .faces
                    .get(face_id.0)
                    .ok_or(ConvexBRepError::InvalidTopology)?;
                if !is_planar_surface(&face.surface) || !face.inner_loops.is_empty() {
                    return Err(ConvexBRepError::UnsupportedFace { face: face_id.0 });
                }
                let loop_item = topology
                    .loops
                    .get(face.outer_loop.0)
                    .ok_or(ConvexBRepError::InvalidTopology)?;
                let mut vertices = Vec::with_capacity(loop_item.edges.len());
                for oriented in &loop_item.edges {
                    let edge = topology
                        .edges
                        .get(oriented.edge_id.0)
                        .ok_or(ConvexBRepError::InvalidTopology)?;
                    if !matches!(&edge.curve, CurveGeometry::Line { .. }) {
                        return Err(ConvexBRepError::UnsupportedFace { face: face_id.0 });
                    }
                    let vertex_id = match oriented.orientation {
                        EdgeOrientation::Forward => edge.start_vertex,
                        EdgeOrientation::Reversed => edge.end_vertex,
                    };
                    vertices.push(
                        topology
                            .vertices
                            .get(vertex_id.0)
                            .ok_or(ConvexBRepError::InvalidTopology)?
                            .point,
                    );
                }
                let plane = plane_from_vertices(&vertices, tolerance)?;
                let boundary = ConvexPlanarLoop::new(vertices, plane, tolerance)
                    .map_err(ConvexBRepError::Plane)?;
                faces.push(ExactConvexFace {
                    source_names: alloc::vec![format!("{source_prefix}/face/{}", face_id.0)],
                    boundary,
                });
            }
            ExactConvexSolid::new(faces, tolerance).map_err(ConvexBRepError::Convex)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(ExactConvexCellSet {
        source_solid_count: topology.solids.len(),
        cells,
        exact_union: true,
    })
}

/// 把凸半空间实体重建为标准闭合 B-Rep。
pub fn brep_from_convex_solid(
    solid: &ExactConvexSolid,
    tolerance: f32,
) -> Result<ConvexBRepResult, ConvexBRepError> {
    validate_tolerance(tolerance)?;
    let sewing_faces = solid
        .faces
        .iter()
        .map(|face| ExactSewingFace {
            source_names: face.source_names.clone(),
            boundary: face.boundary.vertices.clone(),
        })
        .collect::<Vec<_>>();
    let sewn = sew_exact_faces(&sewing_faces, tolerance).map_err(ConvexBRepError::Sewing)?;
    let mut topology = BRepTopology::new();
    let vertex_ids = sewn
        .vertices
        .iter()
        .map(|point| topology.add_vertex(*point))
        .collect::<Vec<_>>();
    let mut edge_ids = BTreeMap::<(usize, usize), EdgeId>::new();
    let mut face_ids = Vec::with_capacity(sewn.faces.len());
    for (face_index, indices) in sewn.faces.iter().enumerate() {
        let loop_id = topology.add_loop(true);
        let mut oriented_edges = Vec::with_capacity(indices.len());
        for index in 0..indices.len() {
            let start = indices[index];
            let end = indices[(index + 1) % indices.len()];
            let key = if start < end {
                (start, end)
            } else {
                (end, start)
            };
            let edge_id = *edge_ids.entry(key).or_insert_with(|| {
                topology.add_edge(
                    vertex_ids[key.0],
                    vertex_ids[key.1],
                    CurveGeometry::Line {
                        start: sewn.vertices[key.0],
                        end: sewn.vertices[key.1],
                    },
                    (0.0, 1.0),
                )
            });
            oriented_edges.push(OrientedEdge {
                edge_id,
                orientation: if start < end {
                    EdgeOrientation::Forward
                } else {
                    EdgeOrientation::Reversed
                },
            });
        }
        topology.loops[loop_id.0].edges = oriented_edges;
        let boundary = &solid.faces[face_index].boundary;
        let origin = boundary.vertices[0];
        let u = normalized(boundary.vertices[1] - origin);
        let v = cross(boundary.plane.normal, u);
        let face_id = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(origin, u, v)),
            loop_id,
        );
        topology.faces[face_id.0].orientation = FaceOrientation::Forward;
        crate::populate_planar_face_pcurves(&mut topology, face_id, origin, u, v, tolerance)
            .map_err(|_| ConvexBRepError::InvalidTopology)?;
        face_ids.push(face_id);
    }
    let shell_id = topology.add_shell(true);
    topology.shells[shell_id.0].faces = face_ids;
    topology.add_solid(shell_id);
    Ok(ConvexBRepResult {
        topology,
        face_sources: sewn.face_sources,
    })
}

fn plane_from_vertices(
    vertices: &[XYZ<f32>],
    tolerance: f32,
) -> Result<ExactPlane, ConvexBRepError> {
    let Some(origin) = vertices.first().copied() else {
        return Err(ConvexBRepError::InvalidTopology);
    };
    for first in 1..vertices.len() {
        for second in first + 1..vertices.len() {
            if let Ok(plane) = ExactPlane::from_frame(
                origin,
                vertices[first] - origin,
                vertices[second] - origin,
                tolerance,
            ) {
                return Ok(plane);
            }
        }
    }
    Err(ConvexBRepError::InvalidTopology)
}

fn is_planar_surface(surface: &SurfaceGeometry) -> bool {
    matches!(
        surface,
        SurfaceGeometry::Plane(_)
            | SurfaceGeometry::CurveExtrusion {
                profile: CurveGeometry::Line { .. },
                ..
            }
    )
}

fn validate_tolerance(tolerance: f32) -> Result<(), ConvexBRepError> {
    if tolerance.is_finite() && tolerance > 0.0 {
        Ok(())
    } else {
        Err(ConvexBRepError::InvalidTolerance)
    }
}

fn normalized(value: XYZ<f32>) -> XYZ<f32> {
    value / (value.x * value.x + value.y * value.y + value.z * value.z).sqrt()
}

fn cross(a: XYZ<f32>, b: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}
