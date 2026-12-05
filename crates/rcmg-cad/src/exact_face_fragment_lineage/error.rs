//! 原面片谱系错误数据合同；字段和公共导出不变。
use super::*;

/// 面片谱系维护或路由错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FaceFragmentLineageError {
    /// 拓扑、交线图、链或选项无效。
    InvalidInput,
    /// 待替换面不是当前叶子。
    UnknownDescendant(FaceId),
    /// 分裂替换集合缺少父面、子面不足或包含重复项。
    InvalidReplacement,
    /// 分支或退化交线链不能直接分裂面。
    UnsupportedChainKind,
    /// 后代面参数域构造失败。
    ParameterDomain(FaceId, PCurveDomainError),
    /// 解析交线不能转换为 B-Rep 曲线。
    CurveConversion,
    /// 三维交线样本不能投影到来源曲面。
    Projection,
    /// 投影失败并保留图边及底层确定性数值诊断。
    ProjectionDiagnostic {
        /// 失败的权威交线图边。
        graph_edge: crate::IntersectionEdgeId,
        /// 转换后的三维交线类型。
        curve_kind: &'static str,
        /// 保留原始 B-Rep 参数语义的曲面类型。
        surface_kind: &'static str,
        /// 三维交线原生参数区间位模式。
        range_bits: [u32; 2],
        /// p-curve 投影器保留的原始失败原因。
        source: alloc::boxed::Box<IntersectionMaterializeError>,
    },
    /// 交线样本跨越多个现有后代面，必须先在旧边界处分段。
    CrossesDescendants,
    /// 交线的全部内部样本均位于当前操作数叶子参数域之外。
    OutsideDescendants,
    /// 已细分链中的具体图边仍跨越多个后代面。
    PartitionEdgeCrossesDescendants(crate::IntersectionEdgeId),
    /// 多个后代面同时包含整条链，谱系或容差存在歧义。
    AmbiguousRoute,
    /// 多个后代面同时包含整条链，并保留候选分类证据。
    AmbiguousRouteDetailed(alloc::boxed::Box<AmbiguousRouteDiagnostics>),
    /// 缺少具体曲线对上下文的参数曲线求值失败。
    BoundaryIntersection,
    /// 叶子面边界参数曲线求值失败及其可重放上下文。
    BoundaryIntersectionDetailed(BoundaryIntersectionDiagnostics),
    /// 来源参数曲线尚未进入具体边界求交即在叶子面域分类阶段求值失败。
    BoundaryDomainSamplingDetailed(alloc::boxed::Box<BoundaryDomainSamplingDiagnostics>),
    /// 叶子面边界参数曲线求交超过确定性预算。
    BoundaryIntersectionLimit,
    /// 叶子面边界参数曲线求交预算及其稳定计数上下文。
    BoundaryIntersectionLimitDetailed(BoundaryIntersectionLimitDiagnostics),
    /// 叶子边界切分后的交线图违反重建协议。
    GraphRebuild(GraphRebuildDiagnostics),
    /// 当前叶子边界缺少可供直接求交的精确 p-curve。
    MissingBoundaryPcurve(EdgeId),
    /// 参数交点未通过来源与边界三维曲线残差认证。
    BoundaryResidual,
    /// 跨叶子图边没有找到可认证的内部边界切点。
    MissingBoundaryCut(alloc::boxed::Box<BoundaryCutDiagnostics>),
    /// 已细分 strand 无法按当前叶子面重新组成连续局部链。
    ChainPartition(crate::FaceIntersectionChainError),
    /// 同一图边区间同时匹配多个叶子边界，不能确定性复用。
    AmbiguousBoundaryReuse(crate::IntersectionEdgeId),
    /// 不同 B-Rep 边对同一图区间提供了重叠证书。
    AmbiguousBoundaryReuseDetailed {
        /// 权威图边。
        graph_edge: crate::IntersectionEdgeId,
        /// 第一条候选 B-Rep 边。
        first_brep_edge: EdgeId,
        /// 第二条候选 B-Rep 边。
        second_brep_edge: EdgeId,
        /// 第一条候选所属叶子面。
        first_leaf_face: FaceId,
        /// 第二条候选所属叶子面。
        second_leaf_face: FaceId,
        /// 第一条图子区间位模式。
        first_graph_range_bits: [u32; 2],
        /// 第二条图子区间位模式。
        second_graph_range_bits: [u32; 2],
    },
    /// 复用区间未通过三维权威曲线残差认证。
    BoundaryReuseResidual {
        /// 权威交线图边。
        graph_edge: crate::IntersectionEdgeId,
        /// 尝试复用的 B-Rep 边。
        brep_edge: rcmg_topo::EdgeId,
        /// 未通过认证的拓扑顶点。
        vertex: rcmg_topo::VertexId,
        /// 图边端点参数位模式。
        graph_parameter_bits: u32,
        /// 三维端点残差位模式。
        residual_bits: u32,
        /// 可消费的累计容差预算位模式。
        budget_bits: u32,
        /// 图区间是否反向映射到 B-Rep 区间。
        reversed: bool,
    },
    /// 叶子切点、边界复用和链分区均未完成跨后代路由。
    BoundaryRoutingUnresolved {
        /// 原始叶子边界切点诊断。
        cut: alloc::boxed::Box<BoundaryCutDiagnostics>,
        /// 整段边界复用诊断。
        overlap: alloc::boxed::Box<WholeBoundaryOverlapDiagnostics>,
        /// 分区成功时得到的局部链数量；`None` 表示分区仍跨越后代。
        partitioned_chain_count: Option<usize>,
        /// 分区失败时仍跨越后代面的具体图边。
        partition_graph_edge: Option<crate::IntersectionEdgeId>,
    },
    /// 整段位于叶子边界附近，但所有候选均未通过边界复用证书。
    WholeBoundaryOverlapFailed(alloc::boxed::Box<WholeBoundaryOverlapDiagnostics>),
    /// 为隔离部分重叠区间而分裂 B-Rep 边失败。
    BoundaryReuseSplit(rcmg_topo::EdgeSplitError),
    /// 边界复用切边失败及其全部候选和来源证书。
    BoundaryReuseSplitDetailed(BoundaryReuseSplitDiagnostics),
    /// 切边后无法将认证区间唯一映射到一个实体子边。
    BoundaryReuseChildRemap {
        /// 切分前的 B-Rep 边。
        brep_edge: EdgeId,
        /// 认证请求区间的位模式。
        requested_range_bits: [u32; 2],
        /// 切分产生的全部候选子边区间位模式。
        candidate_range_bits: Vec<[u32; 2]>,
    },
    /// 权威交线图重建失败。
    Graph(crate::IntersectionGraphError),
}
