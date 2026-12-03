//! 面向参数化特征历史的稳定 B-Rep 子形引用与重解析。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;
use rcmg_spatial::KdPoint;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId, SurfaceGeometry, VertexId};

/// 可被持久命名、特征选择或拓扑迁移引用的子形种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ExactSubshapeKind {
    #[doc = "顶点子形状。"]
    Vertex,
    #[doc = "边子形状或结果元素。"]
    Edge,
    #[doc = "线框子形状。"]
    Wire,
    #[doc = "环子形状。"]
    Loop,
    #[doc = "面子形状或结果元素。"]
    Face,
    #[doc = "壳子形状、抽壳特征或结果元素。"]
    Shell,
    #[doc = "实体子形状或结果元素。"]
    Solid,
    #[doc = "复合体子形状。"]
    Compound,
}

/// 子形几何与局部拓扑签名。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSubshapeSignature {
    /// 子形代表点。
    pub anchor: XYZ<f32>,
    /// 边弦长或面边界包围盒对角线。
    pub measure: f32,
    /// 几何类型标签。
    pub geometry_tag: u16,
    /// 顶点关联边数、边出现次数或面边界边数。
    pub adjacency_degree: usize,
}

/// 跨特征重建仍可解析的子形引用。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSubshapeReference {
    /// 子形种类。
    pub kind: ExactSubshapeKind,
    /// 创建引用时的本地索引，优先用于快速路径。
    pub original_index: usize,
    /// 创建引用时的几何与邻接签名。
    pub signature: ExactSubshapeSignature,
    /// 允许重解析的空间容差。
    pub tolerance: f32,
}

/// 已在当前拓扑中解析的子形。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactResolvedSubshape {
    #[doc = "顶点子形状。"]
    Vertex(VertexId),
    #[doc = "边子形状或结果元素。"]
    Edge(EdgeId),
    #[doc = "面子形状或结果元素。"]
    Face(FaceId),
}

impl ExactResolvedSubshape {
    /// 返回当前拓扑内的子形索引。
    pub const fn index(self) -> usize {
        match self {
            Self::Vertex(id) => id.0,
            Self::Edge(id) => id.0,
            Self::Face(id) => id.0,
        }
    }
}

/// 一个满足几何与邻接签名的重解析候选。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSubshapeCandidate {
    /// 候选子形。
    pub shape: ExactResolvedSubshape,
    /// 归一化几何差异，越小越接近原引用。
    pub score: f32,
    /// 候选是否仍位于原本地索引。
    pub original_index: bool,
}

/// 稳定子形重解析的统一策略。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactSubshapeResolveOptions {
    /// 空间容差相对于引用容差的放大倍数。
    pub anchor_tolerance_multiplier: f32,
    /// 最优候选与次优候选判为歧义的归一化分数间隔。
    pub ambiguity_score_tolerance: f32,
}

impl Default for ExactSubshapeResolveOptions {
    fn default() -> Self {
        Self {
            anchor_tolerance_multiplier: 8.0,
            ambiguity_score_tolerance: 1.0e-4,
        }
    }
}

/// 统一稳定子形重解析结论。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactSubshapeResolution {
    /// 存在唯一最优候选。
    Unique(ExactSubshapeCandidate),
    /// 多个候选在策略阈值内不可区分。
    Ambiguous(Vec<ExactSubshapeCandidate>),
    /// 没有满足几何与邻接合同的候选。
    Missing,
}

/// 稳定子形引用构造或解析错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSubshapeReferenceError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 当前几何签名解析器不支持该层级，持久身份本身仍然有效。
    UnsupportedKind(ExactSubshapeKind),
    /// 无法解析目标子形状。
    MissingSubshape,
    /// 存在多个满足引用条件的子形状。
    AmbiguousSubshape,
}

impl fmt::Display for ExactSubshapeReferenceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "稳定子形引用输入无效",
            Self::UnsupportedKind(_) => "该子形种类不支持几何签名重解析",
            Self::MissingSubshape => "稳定子形引用在当前拓扑中没有匹配项",
            Self::AmbiguousSubshape => "稳定子形引用在当前拓扑中存在等价候选",
        })
    }
}

impl ExactSubshapeReference {
    /// 捕获一个顶点的稳定引用。
    pub fn vertex(
        topology: &BRepTopology,
        id: VertexId,
        tolerance: f32,
    ) -> Result<Self, ExactSubshapeReferenceError> {
        validate(topology, tolerance)?;
        let vertex = topology
            .vertices
            .get(id.0)
            .ok_or(ExactSubshapeReferenceError::InvalidInput)?;
        Ok(Self {
            kind: ExactSubshapeKind::Vertex,
            original_index: id.0,
            tolerance,
            signature: ExactSubshapeSignature {
                anchor: vertex.point,
                measure: 0.0,
                geometry_tag: 0,
                adjacency_degree: topology
                    .edges
                    .iter()
                    .filter(|edge| edge.start_vertex == id || edge.end_vertex == id)
                    .count(),
            },
        })
    }

    /// 捕获一条边的稳定引用。
    pub fn edge(
        topology: &BRepTopology,
        id: EdgeId,
        tolerance: f32,
    ) -> Result<Self, ExactSubshapeReferenceError> {
        validate(topology, tolerance)?;
        Ok(Self {
            kind: ExactSubshapeKind::Edge,
            original_index: id.0,
            tolerance,
            signature: edge_signature(topology, id)
                .ok_or(ExactSubshapeReferenceError::InvalidInput)?,
        })
    }

    /// 捕获一张面的稳定引用。
    pub fn face(
        topology: &BRepTopology,
        id: FaceId,
        tolerance: f32,
    ) -> Result<Self, ExactSubshapeReferenceError> {
        validate(topology, tolerance)?;
        Ok(Self {
            kind: ExactSubshapeKind::Face,
            original_index: id.0,
            tolerance,
            signature: face_signature(topology, id)
                .ok_or(ExactSubshapeReferenceError::InvalidInput)?,
        })
    }

    /// 在当前拓扑中解析唯一最优子形。
    pub fn resolve(
        &self,
        topology: &BRepTopology,
    ) -> Result<ExactResolvedSubshape, ExactSubshapeReferenceError> {
        match self.resolve_detailed(topology, ExactSubshapeResolveOptions::default())? {
            ExactSubshapeResolution::Unique(candidate) => Ok(candidate.shape),
            ExactSubshapeResolution::Ambiguous(_) => {
                Err(ExactSubshapeReferenceError::AmbiguousSubshape)
            }
            ExactSubshapeResolution::Missing => Err(ExactSubshapeReferenceError::MissingSubshape),
        }
    }

    /// 按统一策略返回唯一、歧义或缺失结论及可审查候选。
    pub fn resolve_detailed(
        &self,
        topology: &BRepTopology,
        options: ExactSubshapeResolveOptions,
    ) -> Result<ExactSubshapeResolution, ExactSubshapeReferenceError> {
        validate_options(options)?;
        if let Some((shape, signature)) = original_candidate(self, topology)
            && signature_matches(self, signature, options.anchor_tolerance_multiplier)
        {
            return Ok(ExactSubshapeResolution::Unique(ExactSubshapeCandidate {
                shape,
                score: score(self.signature, signature, self.tolerance),
                original_index: true,
            }));
        }
        let scored = self.candidates_with_options(topology, options)?;
        let Some(best) = scored.first().copied() else {
            return Ok(ExactSubshapeResolution::Missing);
        };
        let ambiguous = scored
            .iter()
            .copied()
            .take_while(|candidate| {
                (candidate.score - best.score).abs() <= options.ambiguity_score_tolerance
            })
            .collect::<Vec<_>>();
        if ambiguous.len() > 1 {
            Ok(ExactSubshapeResolution::Ambiguous(ambiguous))
        } else {
            Ok(ExactSubshapeResolution::Unique(best))
        }
    }

    /// 返回全部签名匹配候选，按归一化几何差异稳定排序。
    pub fn candidates(
        &self,
        topology: &BRepTopology,
    ) -> Result<Vec<ExactSubshapeCandidate>, ExactSubshapeReferenceError> {
        self.candidates_with_options(topology, ExactSubshapeResolveOptions::default())
    }

    /// 按显式策略返回全部签名匹配候选。
    pub fn candidates_with_options(
        &self,
        topology: &BRepTopology,
        options: ExactSubshapeResolveOptions,
    ) -> Result<Vec<ExactSubshapeCandidate>, ExactSubshapeReferenceError> {
        validate(topology, self.tolerance)?;
        validate_options(options)?;
        let candidates: Vec<(ExactResolvedSubshape, ExactSubshapeSignature)> = match self.kind {
            ExactSubshapeKind::Vertex => (0..topology.vertices.len())
                .filter_map(|index| {
                    let id = VertexId(index);
                    vertex_signature(topology, id)
                        .map(|signature| (ExactResolvedSubshape::Vertex(id), signature))
                })
                .collect(),
            ExactSubshapeKind::Edge => (0..topology.edges.len())
                .filter_map(|index| {
                    let id = EdgeId(index);
                    edge_signature(topology, id)
                        .map(|signature| (ExactResolvedSubshape::Edge(id), signature))
                })
                .collect(),
            ExactSubshapeKind::Face => (0..topology.faces.len())
                .filter_map(|index| {
                    let id = FaceId(index);
                    face_signature(topology, id)
                        .map(|signature| (ExactResolvedSubshape::Face(id), signature))
                })
                .collect(),
            kind => return Err(ExactSubshapeReferenceError::UnsupportedKind(kind)),
        };
        let mut scored = candidates
            .into_iter()
            .filter(|(_, signature)| {
                signature_matches(self, *signature, options.anchor_tolerance_multiplier)
            })
            .map(|(shape, signature)| ExactSubshapeCandidate {
                shape,
                score: score(self.signature, signature, self.tolerance),
                original_index: shape.index() == self.original_index,
            })
            .collect::<Vec<_>>();
        scored.sort_by(|first, second| {
            first
                .score
                .total_cmp(&second.score)
                .then_with(|| first.shape.index().cmp(&second.shape.index()))
        });
        Ok(scored)
    }
}

/// 根据模型尺度给出稳定子形重解析的推荐空间容差。
pub fn recommended_exact_subshape_tolerance(
    topology: &BRepTopology,
) -> Result<f32, ExactSubshapeReferenceError> {
    topology
        .validate()
        .map_err(|_| ExactSubshapeReferenceError::InvalidInput)?;
    let first = topology
        .vertices
        .first()
        .ok_or(ExactSubshapeReferenceError::InvalidInput)?
        .point;
    let (minimum, maximum) = topology
        .vertices
        .iter()
        .map(|vertex| vertex.point)
        .try_fold((first, first), |(minimum, maximum), point| {
            point.is_finite().then_some((
                XYZ::new(
                    minimum.x.min(point.x),
                    minimum.y.min(point.y),
                    minimum.z.min(point.z),
                ),
                XYZ::new(
                    maximum.x.max(point.x),
                    maximum.y.max(point.y),
                    maximum.z.max(point.z),
                ),
            ))
        })
        .ok_or(ExactSubshapeReferenceError::InvalidInput)?;
    Ok((maximum - minimum).length().max(1.0) * 1.0e-6)
}

fn original_candidate(
    reference: &ExactSubshapeReference,
    topology: &BRepTopology,
) -> Option<(ExactResolvedSubshape, ExactSubshapeSignature)> {
    match reference.kind {
        ExactSubshapeKind::Vertex => {
            let id = VertexId(reference.original_index);
            vertex_signature(topology, id)
                .map(|signature| (ExactResolvedSubshape::Vertex(id), signature))
        }
        ExactSubshapeKind::Edge => {
            let id = EdgeId(reference.original_index);
            edge_signature(topology, id)
                .map(|signature| (ExactResolvedSubshape::Edge(id), signature))
        }
        ExactSubshapeKind::Face => {
            let id = FaceId(reference.original_index);
            face_signature(topology, id)
                .map(|signature| (ExactResolvedSubshape::Face(id), signature))
        }
        ExactSubshapeKind::Wire
        | ExactSubshapeKind::Loop
        | ExactSubshapeKind::Shell
        | ExactSubshapeKind::Solid
        | ExactSubshapeKind::Compound => None,
    }
}

fn signature_matches(
    reference: &ExactSubshapeReference,
    signature: ExactSubshapeSignature,
    anchor_tolerance_multiplier: f32,
) -> bool {
    signature.geometry_tag == reference.signature.geometry_tag
        && signature.adjacency_degree == reference.signature.adjacency_degree
        && (signature.anchor - reference.signature.anchor).length()
            <= reference.tolerance * anchor_tolerance_multiplier
}

fn score(expected: ExactSubshapeSignature, actual: ExactSubshapeSignature, tolerance: f32) -> f32 {
    (expected.anchor - actual.anchor).length() / tolerance
        + (expected.measure - actual.measure).abs() / expected.measure.abs().max(tolerance)
}

fn vertex_signature(topology: &BRepTopology, id: VertexId) -> Option<ExactSubshapeSignature> {
    let vertex = topology.vertices.get(id.0)?;
    Some(ExactSubshapeSignature {
        anchor: vertex.point,
        measure: 0.0,
        geometry_tag: 0,
        adjacency_degree: topology
            .edges
            .iter()
            .filter(|edge| edge.start_vertex == id || edge.end_vertex == id)
            .count(),
    })
}

fn edge_signature(topology: &BRepTopology, id: EdgeId) -> Option<ExactSubshapeSignature> {
    let edge = topology.edges.get(id.0)?;
    let start = topology.vertices.get(edge.start_vertex.0)?.point;
    let end = topology.vertices.get(edge.end_vertex.0)?.point;
    let middle = rcmg_topo::evaluate_curve(
        &edge.curve,
        (edge.parameter_range.0 + edge.parameter_range.1) * 0.5,
    );
    Some(ExactSubshapeSignature {
        anchor: middle,
        measure: (end - start).length(),
        geometry_tag: curve_tag(&edge.curve),
        adjacency_degree: topology
            .loops
            .iter()
            .map(|item| {
                item.edges
                    .iter()
                    .filter(|value| value.edge_id == id)
                    .count()
            })
            .sum(),
    })
}

fn face_signature(topology: &BRepTopology, id: FaceId) -> Option<ExactSubshapeSignature> {
    let face = topology.faces.get(id.0)?;
    let loop_item = topology.loops.get(face.outer_loop.0)?;
    let points = loop_item
        .edges
        .iter()
        .filter_map(|occurrence| {
            let edge = topology.edges.get(occurrence.edge_id.0)?;
            topology
                .vertices
                .get(edge.start_vertex.0)
                .map(|vertex| vertex.point)
        })
        .collect::<Vec<_>>();
    let first = *points.first()?;
    let (minimum, maximum, sum) =
        points
            .iter()
            .copied()
            .fold((first, first, XYZ::ZERO), |value, point| {
                (
                    XYZ::new(
                        value.0.x.min(point.x),
                        value.0.y.min(point.y),
                        value.0.z.min(point.z),
                    ),
                    XYZ::new(
                        value.1.x.max(point.x),
                        value.1.y.max(point.y),
                        value.1.z.max(point.z),
                    ),
                    value.2 + point,
                )
            });
    Some(ExactSubshapeSignature {
        anchor: sum / points.len() as f32,
        measure: (maximum - minimum).length(),
        geometry_tag: surface_tag(&face.surface),
        adjacency_degree: loop_item.edges.len() + face.inner_loops.len(),
    })
}

fn curve_tag(curve: &CurveGeometry) -> u16 {
    match curve {
        CurveGeometry::Nurbs(_) => 1,
        CurveGeometry::Line { .. } => 2,
        CurveGeometry::Arc { .. } => 3,
        CurveGeometry::CircularArc { .. } => 4,
        CurveGeometry::SweepRail { .. } => 5,
        CurveGeometry::LoftRail { .. } => 6,
    }
}
fn surface_tag(surface: &SurfaceGeometry) -> u16 {
    match surface {
        SurfaceGeometry::Plane(_) => 1,
        SurfaceGeometry::Cylinder(_) => 2,
        SurfaceGeometry::Sphere(_) => 3,
        SurfaceGeometry::Cone(_) => 4,
        SurfaceGeometry::Torus(_) => 5,
        SurfaceGeometry::Nurbs(_) => 6,
        _ => 255,
    }
}
fn validate(topology: &BRepTopology, tolerance: f32) -> Result<(), ExactSubshapeReferenceError> {
    if topology.validate().is_err() || !tolerance.is_finite() || tolerance <= 0.0 {
        Err(ExactSubshapeReferenceError::InvalidInput)
    } else {
        Ok(())
    }
}

fn validate_options(
    options: ExactSubshapeResolveOptions,
) -> Result<(), ExactSubshapeReferenceError> {
    if options.anchor_tolerance_multiplier.is_finite()
        && options.anchor_tolerance_multiplier > 0.0
        && options.ambiguity_score_tolerance.is_finite()
        && options.ambiguity_score_tolerance >= 0.0
    {
        Ok(())
    } else {
        Err(ExactSubshapeReferenceError::InvalidInput)
    }
}
