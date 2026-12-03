//! 单个布尔操作数全部面交线链的事务式谱系路由与批量物化。

extern crate alloc;

mod mapping_views;
mod mapping_registry;
mod timing;
mod attempt;

pub(crate) use attempt::{
    OperandIntersectionPreparation, attempt_materialize_operand_intersections_owned,
    materialize_prepared_operand_intersections_owned, prepare_operand_intersections,
};
use alloc::{boxed::Box, vec::Vec};
use core::fmt;
use rcmg_topo::{BRepTopology, FaceId};

use crate::{
    CertifiedBoundaryReuse, ExactIntersectionGraph, FaceFragmentLineage,
    FaceFragmentLineageError, FaceIntersectionChain, FaceIntersectionChainError,
    IntersectionComponentKind, IntersectionEdgeId,
    IntersectionFaceRef,
    IntersectionMaterializeError, IntersectionMaterializeOptions, IntersectionOperand,
    MaterializedIntersectionEdge, exact_face_intersection_chain::extract_operand_face_chains,
    exact_intersection_materialize::try_materialize_closed_face_chain_on_face_auto_parameterized,
    exact_intersection_open_materialize::materialize_open_face_chain_on_face_auto_parameterized_batch,
};
use crate::exact_face_fragment_lineage::BoundaryReuseResolution;
use crate::exact_face_fragment_lineage::boundary_reuse::BoundaryReuseContext;
use crate::exact_face_fragment_lineage::boundary_reuse::OperandBoundaryOverlapArrangement;
use crate::exact_intersection_trim::FaceParameterization;
use timing::{MaterializeStageTrace, OperandMaterializeStage, OperandMaterializeTiming};
use mapping_registry::OperandMappingRegistry;

/// 一条面局部交线完成物化后的稳定记录。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterializedOperandFaceChain {
    /// 交线图中的稳定来源面。
    pub source_face: IntersectionFaceRef,
    /// 执行本次分裂的谱系叶子面。
    pub target_face: FaceId,
    /// 局部交线拓扑类型。
    pub kind: IntersectionComponentKind,
    /// 本次分裂后替代目标面的叶子面集合。
    pub result_faces: Vec<FaceId>,
    /// 全局交线图边到本操作数 B-Rep 边的映射。
    pub edges: Vec<MaterializedIntersectionEdge>,
    /// 未重复分裂、直接复用当前叶子边界的强类型区间映射。
    pub reused_edges: Vec<CertifiedBoundaryReuse>,
}

/// 操作数局部裁剪域对全局交线图边的显式排除原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OperandIntersectionExclusionReason {
    /// 图边全部内部样本均位于该操作数当前叶子参数域之外。
    OutsideLeafDomains,
}

/// 一条不参与当前操作数物化与双侧焊接的认证记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExcludedOperandIntersectionEdge {
    /// 被排除的全局交线图边。
    pub graph_edge: IntersectionEdgeId,
    /// 执行参数域认证的稳定来源面。
    pub source_face: IntersectionFaceRef,
    /// 排除原因。
    pub reason: OperandIntersectionExclusionReason,
}

/// 一个操作数全部交线物化后的结果。
#[derive(Debug, Clone, PartialEq)]
pub struct MaterializedOperandIntersections {
    /// 被处理的布尔操作数。
    pub operand: IntersectionOperand,
    /// 按确定顺序完成的局部链记录。
    pub chains: Vec<MaterializedOperandFaceChain>,
    /// 每张原始交线面的最终叶子谱系。
    pub lineages: Vec<FaceFragmentLineage>,
    /// 操作数内全部交线图边映射。
    pub edges: Vec<MaterializedIntersectionEdge>,
    /// 本操作数全部经过双域认证的既有边界复用映射。
    pub reused_edges: Vec<CertifiedBoundaryReuse>,
    /// 经当前操作数参数域认证、不应参与本操作数物化和焊接的图边。
    pub excluded_edges: Vec<ExcludedOperandIntersectionEdge>,
}

/// 一次物化尝试的强类型结果；细分图必须由上层让两操作数共同重放。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum OperandIntersectionMaterializeAttempt {
    /// 当前权威图可完整物化。
    Complete(MaterializedOperandIntersections),
    /// 当前链跨叶子边界，返回保持谱系的新权威细分图。
    RefinedGraph(ExactIntersectionGraph),
}

/// 消费候选拓扑的一次物化结果，供已经拥有事务副本的上层避免重复深拷贝。
pub(crate) enum OwnedOperandIntersectionMaterializeAttempt {
    /// 当前权威图可完整物化，并返回已提交到候选中的拓扑。
    Complete {
        topology: Box<BRepTopology>,
        materialization: MaterializedOperandIntersections,
    },
    /// 当前链跨叶子边界；候选拓扑被丢弃，只返回新权威细分图。
    RefinedGraph(ExactIntersectionGraph),
}

/// 保留公开物化入口的事务语义：失败或请求细分时不得修改调用方拓扑。
pub(crate) fn attempt_materialize_operand_intersections(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
    allow_boundary_reuse: bool,
) -> Result<OperandIntersectionMaterializeAttempt, OperandIntersectionMaterializeError> {
    match attempt_materialize_operand_intersections_owned(
        topology.clone(),
        graph,
        operand,
        options,
        allow_boundary_reuse,
    )? {
        OwnedOperandIntersectionMaterializeAttempt::Complete {
            topology: candidate,
            materialization,
        } => {
            *topology = *candidate;
            Ok(OperandIntersectionMaterializeAttempt::Complete(
                materialization,
            ))
        }
        OwnedOperandIntersectionMaterializeAttempt::RefinedGraph(refined) => {
            Ok(OperandIntersectionMaterializeAttempt::RefinedGraph(refined))
        }
    }
}

/// 操作数交线批量物化错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OperandIntersectionMaterializeError {
    /// 面局部交线链提取失败。
    ChainExtraction(FaceIntersectionChainError),
    /// 分支或退化交线必须先规则化。
    UnsupportedChain(IntersectionFaceRef, IntersectionComponentKind),
    /// 来源面没有对应谱系。
    MissingLineage(IntersectionFaceRef),
    /// 来源面不是当前支持的标准解析曲面。
    UnsupportedSurface(FaceId),
    /// 交线链无法路由到唯一叶子面。
    Routing(FaceFragmentLineageError),
    /// 单链实体化或面分裂失败。
    Materialize(IntersectionMaterializeError),
    /// 保留来源面、目标叶子面和链类型的物化诊断。
    MaterializeOnFace {
        /// 原始操作数面。
        source: IntersectionFaceRef,
        /// 实际分裂的叶子面。
        target: FaceId,
        /// 交线类型。
        kind: IntersectionComponentKind,
        /// 具体几何或拓扑错误。
        error: IntersectionMaterializeError,
        /// 分裂前边界复用阶段收集的有界拒绝证据。
        overlap: Option<
            alloc::boxed::Box<
                crate::exact_face_fragment_lineage::WholeBoundaryOverlapDiagnostics,
            >,
        >,
    },
    /// 面分裂没有产生满足谱系契约的新叶子面。
    InvalidSplitResult,
    /// 权威交线图细分经规则化后没有发生变化，无法继续固定点演算。
    NonProgressingRefinement,
    /// 两操作数共享图细分超过确定性迭代预算。
    RefinementLimit,
}

impl fmt::Display for OperandIntersectionMaterializeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChainExtraction(error) => write!(formatter, "操作数面交线链提取失败: {error}"),
            Self::UnsupportedChain(face, kind) => {
                write!(formatter, "面 {:?} 的 {:?} 交线链尚未规则化", face, kind)
            }
            Self::MissingLineage(face) => write!(formatter, "来源面 {:?} 缺少面片谱系", face),
            Self::UnsupportedSurface(face) => {
                write!(formatter, "面 {:?} 不是受支持的解析曲面", face)
            }
            Self::Routing(error) => write!(formatter, "操作数交线谱系路由失败: {error}"),
            Self::Materialize(error) => write!(formatter, "操作数交线实体化失败: {error}"),
            Self::MaterializeOnFace {
                source,
                target,
                kind,
                error,
                overlap,
            } => write!(
                formatter,
                "操作数 {source:?} 在叶子面 {target:?} 物化 {kind:?} 失败: {error}; 边界复用诊断={overlap:?}"
            ),
            Self::InvalidSplitResult => formatter.write_str("面分裂没有产生有效谱系叶子"),
            Self::NonProgressingRefinement => {
                formatter.write_str("权威交线图细分没有取得单调进展")
            }
            Self::RefinementLimit => formatter.write_str("两操作数共享图细分超过确定性预算"),
        }
    }
}

/// 事务式物化一个操作数在全局交线图中的全部局部链。
pub fn materialize_operand_intersections(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOperandIntersections, OperandIntersectionMaterializeError> {
    match attempt_materialize_operand_intersections(topology, graph, operand, options, false)? {
        OperandIntersectionMaterializeAttempt::Complete(result) => Ok(result),
        OperandIntersectionMaterializeAttempt::RefinedGraph(_) => Err(
            OperandIntersectionMaterializeError::Routing(
                FaceFragmentLineageError::CrossesDescendants,
            ),
        ),
    }
}

/// 显式启用经过双域认证的既有边界复用；默认 builder 不调用此入口。
pub fn materialize_operand_intersections_with_boundary_reuse(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    operand: IntersectionOperand,
    options: IntersectionMaterializeOptions,
) -> Result<MaterializedOperandIntersections, OperandIntersectionMaterializeError> {
    match attempt_materialize_operand_intersections(topology, graph, operand, options, true)? {
        OperandIntersectionMaterializeAttempt::Complete(result) => Ok(result),
        OperandIntersectionMaterializeAttempt::RefinedGraph(_) => Err(
            OperandIntersectionMaterializeError::Routing(
                FaceFragmentLineageError::CrossesDescendants,
            ),
        ),
    }
}
