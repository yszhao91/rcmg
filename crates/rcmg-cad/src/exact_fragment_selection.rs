//! 已分裂解析 B-Rep 面片的统一布尔分类。

extern crate alloc;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::{BRepTopology, FaceId, PCurveDomainOptions};

use crate::{
    AnalyticFacePreparationCache, AnalyticSolidError, BooleanFragmentDecision,
    BooleanNeighborhoodClassifier, BooleanOperandSide, ExactAnalyticSolid, ExactBooleanOperation,
    ExactFaceProbe, ExactShellClassifierError, FaceProbeError, classify_boolean_fragment,
    probe_analytic_face_with_cache,
};

mod coincident_ownership;
mod result_boundary;

pub(crate) use coincident_ownership::{
    CoincidentFragmentOwnershipRequest, resolve_coincident_tool_fragment_ownership,
};
pub(crate) use result_boundary::{
    ResultBoundarySelectionRequest, classify_result_boundary_fragments_with_cache,
};

/// 布尔分裂产生的浮点零测度面片不进入邻域分类，其余探针失败仍保持严格错误。
fn probe_fragment(
    topology: &BRepTopology,
    face_id: FaceId,
    domain_options: PCurveDomainOptions,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<Option<ExactFaceProbe>, FragmentSelectionError> {
    match probe_analytic_face_with_cache(topology, face_id, domain_options, cache) {
        Ok(probe) => Ok(Some(probe)),
        Err(error) if error.is_roundoff_degenerate() => Ok(None),
        Err(error) => Err(FragmentSelectionError::FaceProbe { face_id, error }),
    }
}

/// 一张已分裂面片的布尔选择结果。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassifiedBooleanFragment {
    /// 来源拓扑中的面 ID。
    pub face_id: FaceId,
    /// 对结果边界的处理决定。
    pub decision: BooleanFragmentDecision,
}

/// 统一成员关系分类器的领域错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FragmentClassifierError {
    /// 解析实体分类失败。
    Analytic(AnalyticSolidError),
    /// 壳子形状、抽壳特征或结果元素。
    Shell(ExactShellClassifierError),
}

impl From<AnalyticSolidError> for FragmentClassifierError {
    fn from(error: AnalyticSolidError) -> Self {
        Self::Analytic(error)
    }
}

impl From<ExactShellClassifierError> for FragmentClassifierError {
    fn from(error: ExactShellClassifierError) -> Self {
        Self::Shell(error)
    }
}

impl fmt::Display for FragmentClassifierError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Analytic(error) => write!(formatter, "解析原语分类失败: {error}"),
            Self::Shell(error) => write!(formatter, "解析闭壳分类失败: {error}"),
        }
    }
}

/// 批量解析面片分类错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FragmentSelectionError {
    /// Solid、Shell 或 Face 引用失效。
    InvalidTopology,
    /// 输入中重复指定了同一张面。
    DuplicateFace(FaceId),
    /// 无法建立可靠的面内部探针。
    FaceProbe {
        /// 失败的面。
        face_id: FaceId,
        /// 探针错误。
        error: FaceProbeError,
    },
    /// 无法构造重合归属所需的完整参数面域。
    FaceDomain {
        /// 参数域失败的面。
        face_id: FaceId,
        /// p-curve 域构造或离散错误。
        error: rcmg_topo::PCurveDomainError,
    },
    /// 另一个解析实体无法可靠分类探针邻域。
    SolidClassification {
        /// 失败的面。
        face_id: FaceId,
        /// 解析分类错误。
        error: FragmentClassifierError,
    },
}

impl fmt::Display for FragmentSelectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidTopology => formatter.write_str("解析面片分类遇到失效拓扑引用"),
            Self::DuplicateFace(face_id) => write!(formatter, "解析面片 {:?} 被重复分类", face_id),
            Self::FaceProbe { face_id, error } => {
                write!(
                    formatter,
                    "解析面片 {:?} 无法建立内部探针: {error}",
                    face_id
                )
            }
            Self::FaceDomain { face_id, error } => {
                write!(formatter, "解析面片 {:?} 无法构造参数覆盖域: {error}", face_id)
            }
            Self::SolidClassification { face_id, error } => {
                write!(
                    formatter,
                    "解析面片 {:?} 的实体邻域分类失败: {error}",
                    face_id
                )
            }
        }
    }
}

/// 面片分类所需的完整、具名输入。
pub struct FragmentSelectionRequest<'a, C> {
    /// 候选面所在拓扑。
    pub topology: &'a BRepTopology,
    /// 待分类的候选面。
    pub face_ids: &'a [FaceId],
    /// 当前布尔运算。
    pub operation: ExactBooleanOperation,
    /// 候选面所属操作数。
    pub owner: BooleanOperandSide,
    /// 用于内外分类的另一实体。
    pub other_solid: &'a C,
    /// 参数曲线域构造选项。
    pub domain_options: PCurveDomainOptions,
    /// 面两侧探测距离。
    pub probe_distance: f32,
    /// 几何分类容差。
    pub tolerance: f32,
}

/// 批量分类一组已完成交线分裂的解析面片。
pub fn classify_analytic_fragments(
    request: FragmentSelectionRequest<'_, ExactAnalyticSolid>,
) -> Result<Vec<ClassifiedBooleanFragment>, FragmentSelectionError> {
    classify_fragments_with(request)
}

/// 使用任意统一 neighborhood classifier 批量分类已分裂面片。
pub fn classify_fragments_with<C>(
    request: FragmentSelectionRequest<'_, C>,
) -> Result<Vec<ClassifiedBooleanFragment>, FragmentSelectionError>
where
    C: BooleanNeighborhoodClassifier,
    FragmentClassifierError: From<C::Error>,
{
    let mut cache = AnalyticFacePreparationCache::default();
    classify_fragments_with_cache(request, &mut cache)
}

/// 使用共享面准备缓存批量分类已分裂面片。
pub fn classify_fragments_with_cache<C>(
    request: FragmentSelectionRequest<'_, C>,
    cache: &mut AnalyticFacePreparationCache,
) -> Result<Vec<ClassifiedBooleanFragment>, FragmentSelectionError>
where
    C: BooleanNeighborhoodClassifier,
    FragmentClassifierError: From<C::Error>,
{
    let FragmentSelectionRequest {
        topology,
        face_ids,
        operation,
        owner,
        other_solid,
        domain_options,
        probe_distance,
        tolerance,
    } = request;
    let mut classified = Vec::with_capacity(face_ids.len());
    for (index, face_id) in face_ids.iter().copied().enumerate() {
        if topology.faces.get(face_id.0).is_none() {
            return Err(FragmentSelectionError::InvalidTopology);
        }
        if face_ids[..index].contains(&face_id) {
            return Err(FragmentSelectionError::DuplicateFace(face_id));
        }
        let Some(probe) = probe_fragment(topology, face_id, domain_options, cache)? else {
            classified.push(ClassifiedBooleanFragment {
                face_id,
                decision: BooleanFragmentDecision::Discard,
            });
            continue;
        };
        let neighborhood = other_solid
            .classify_other_neighborhood(
            probe.point,
            probe.outward_normal,
            probe_distance,
            tolerance,
            )
            .map_err(|error| FragmentSelectionError::SolidClassification {
                face_id,
                error: FragmentClassifierError::from(error),
            })?;
        let decision = classify_boolean_fragment(operation, owner, neighborhood);
        if std::env::var_os("RCMG_TRACE_BOOLEAN").is_some() {
            std::eprintln!(
                "RCMG fragment classification: face={:?}, owner={:?}, point={:?}, normal={:?}, neighborhood={:?}, decision={:?}",
                face_id,
                owner,
                probe.point,
                probe.outward_normal,
                neighborhood,
                decision,
            );
            if decision == BooleanFragmentDecision::Discard {
                let face = &topology.faces[face_id.0];
                for loop_id in core::iter::once(face.outer_loop)
                    .chain(face.inner_loops.iter().copied())
                {
                    let boundary = topology.loops[loop_id.0]
                        .edges
                        .iter()
                        .map(|usage| {
                            let edge = &topology.edges[usage.edge_id.0];
                            (
                                usage.edge_id,
                                topology.vertices[edge.start_vertex.0].point,
                                topology.vertices[edge.end_vertex.0].point,
                            )
                        })
                        .collect::<Vec<_>>();
                    std::eprintln!(
                        "RCMG discarded fragment loop: face={:?}, owner={:?}, loop={:?}, outer={}, boundary={:?}",
                        face_id,
                        owner,
                        loop_id,
                        topology.loops[loop_id.0].is_outer,
                        boundary,
                    );
                }
            }
        }
        classified.push(ClassifiedBooleanFragment { face_id, decision });
    }
    Ok(classified)
}

/// 完整实体面片分类所需的具名输入。
pub struct AnalyticSolidFragmentSelectionRequest {
    /// 待分类实体在拓扑中的索引。
    pub solid_index: usize,
    /// 当前布尔运算。
    pub operation: ExactBooleanOperation,
    /// 待分类实体所属操作数。
    pub owner: BooleanOperandSide,
    /// 用于内外分类的另一解析实体。
    pub other_solid: ExactAnalyticSolid,
    /// 参数曲线域构造选项。
    pub domain_options: PCurveDomainOptions,
    /// 面两侧探测距离。
    pub probe_distance: f32,
    /// 几何分类容差。
    pub tolerance: f32,
}

/// 批量分类一个拓扑实体全部外壳和内壳面片。
pub fn classify_analytic_solid_fragments(
    topology: &BRepTopology,
    request: AnalyticSolidFragmentSelectionRequest,
) -> Result<Vec<ClassifiedBooleanFragment>, FragmentSelectionError> {
    let AnalyticSolidFragmentSelectionRequest {
        solid_index,
        operation,
        owner,
        other_solid,
        domain_options,
        probe_distance,
        tolerance,
    } = request;
    let solid = topology
        .solids
        .get(solid_index)
        .ok_or(FragmentSelectionError::InvalidTopology)?;
    let mut face_ids = topology
        .shells
        .get(solid.outer_shell.0)
        .ok_or(FragmentSelectionError::InvalidTopology)?
        .faces
        .clone();
    for shell_id in &solid.inner_shells {
        let shell = topology
            .shells
            .get(shell_id.0)
            .ok_or(FragmentSelectionError::InvalidTopology)?;
        face_ids.extend_from_slice(&shell.faces);
    }
    classify_analytic_fragments(FragmentSelectionRequest {
        topology,
        face_ids: &face_ids,
        operation,
        owner,
        other_solid: &other_solid,
        domain_options,
        probe_distance,
        tolerance,
    })
}
