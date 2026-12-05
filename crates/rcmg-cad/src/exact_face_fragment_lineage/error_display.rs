//! 原错误的中文格式化，独立于谱系状态和路由算法。
use super::*;
use core::fmt;

impl fmt::Display for FaceFragmentLineageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("面片谱系路由输入无效"),
            Self::UnknownDescendant(face) => write!(formatter, "面 {:?} 不是当前谱系叶子", face),
            Self::InvalidReplacement => formatter.write_str("面片谱系替换集合无效"),
            Self::UnsupportedChainKind => formatter.write_str("分支或退化交线链不能直接路由"),
            Self::ParameterDomain(face, error) => {
                write!(formatter, "面 {:?} 参数域无效: {error}", face)
            }
            Self::CurveConversion => formatter.write_str("谱系路由无法转换解析交线"),
            Self::Projection => formatter.write_str("谱系路由无法投影交线样本"),
            Self::ProjectionDiagnostic {
                graph_edge,
                curve_kind,
                surface_kind,
                range_bits,
                source,
            } => {
                write!(
                    formatter,
                    "谱系路由图边 {graph_edge:?} 投影失败: curve={curve_kind}, surface={surface_kind}, range=({:?}, {:?}): {source}",
                    f32::from_bits(range_bits[0]),
                    f32::from_bits(range_bits[1]),
                )
            }
            Self::CrossesDescendants => formatter.write_str("交线链跨越多个后代面，必须先分段"),
            Self::OutsideDescendants => formatter.write_str("交线链位于当前操作数叶子参数域之外"),
            Self::PartitionEdgeCrossesDescendants(edge) => {
                write!(formatter, "已细分交线图边 {edge:?} 仍跨越多个后代面")
            }
            Self::AmbiguousRoute => formatter.write_str("交线链同时归属于多个后代面"),
            Self::AmbiguousRouteDetailed(diagnostic) => write!(
                formatter,
                "交线链同时归属于多个后代面: source={:?}, graph_edges={:?}, candidates={:?}",
                diagnostic.source_face, diagnostic.graph_edges, diagnostic.candidates,
            ),
            Self::BoundaryIntersection => formatter.write_str("叶子面边界参数曲线求交失败"),
            Self::BoundaryIntersectionDetailed(diagnostic) => write!(
                formatter,
                "叶子面边界参数曲线求交失败: graph_edge={:?}, boundary_edge={:?}, first={:?} ({}, {}), second={:?} ({}, {}), period={}, side={:?}, stage={:?}, parameter={}, seam_reference={:?}, error={}",
                diagnostic.graph_edge,
                diagnostic.boundary_edge,
                diagnostic.first_kind,
                f32::from_bits(diagnostic.first_range_bits[0]),
                f32::from_bits(diagnostic.first_range_bits[1]),
                diagnostic.second_kind,
                f32::from_bits(diagnostic.second_range_bits[0]),
                f32::from_bits(diagnostic.second_range_bits[1]),
                f32::from_bits(diagnostic.period_bits),
                diagnostic.side,
                diagnostic.stage,
                f32::from_bits(diagnostic.parameter_bits),
                diagnostic.seam_reference_bits.map(f32::from_bits),
                diagnostic.error,
            ),
            Self::BoundaryDomainSamplingDetailed(diagnostic) => write!(
                formatter,
                "叶子面边界参数曲线求交失败: graph_edge={:?}, parent={:?}, strand={:?}, source_name={:?}, source={:?}, source_range=({}, {}), source_native={:?}, boundary=None, boundary_candidates={:?}, period={}, stage={:?}, parameter={}, source_range_bits={:?}, source_native_bits={:?}, error={:?}",
                diagnostic.graph_edge,
                diagnostic.parent_edge,
                diagnostic.strand_id,
                diagnostic.source_name,
                diagnostic.source_kind,
                f32::from_bits(diagnostic.source_range_bits[0]),
                f32::from_bits(diagnostic.source_range_bits[1]),
                diagnostic
                    .source_native_domain_bits
                    .map(|range| [f32::from_bits(range[0]), f32::from_bits(range[1]),]),
                diagnostic.boundary_candidates,
                f32::from_bits(diagnostic.period_bits),
                diagnostic.stage,
                f32::from_bits(diagnostic.parameter_bits),
                diagnostic.source_range_bits,
                diagnostic.source_native_domain_bits,
                diagnostic.error,
            ),
            Self::BoundaryIntersectionLimit => {
                formatter.write_str("叶子面边界参数曲线求交超过确定性预算")
            }
            Self::BoundaryIntersectionLimitDetailed(diagnostic) => write!(
                formatter,
                "叶子面边界参数曲线求交超过确定性预算: graph_edge={:?}, boundary_edge={:?}, first={:?}/{} samples, second={:?}/{} samples, kind={:?}, candidate_pairs={}, budget={}",
                diagnostic.graph_edge,
                diagnostic.boundary_edge,
                diagnostic.first_kind,
                diagnostic.first_samples,
                diagnostic.second_kind,
                diagnostic.second_samples,
                diagnostic.kind,
                diagnostic.candidate_pairs,
                diagnostic.budget,
            ),
            Self::GraphRebuild(diagnostic) => write!(
                formatter,
                "叶子边界细分后的交线图无效: source_edge={:?}, range=({}, {}), native_domain={:?}, reversed={}, source_name={:?}, strand={:?}, parent={:?}, rule={:?}, graph_error={}",
                diagnostic.source_edge,
                f32::from_bits(diagnostic.graph_range_bits[0]),
                f32::from_bits(diagnostic.graph_range_bits[1]),
                diagnostic
                    .curve_native_domain_bits
                    .map(|domain| [f32::from_bits(domain[0]), f32::from_bits(domain[1]),]),
                diagnostic.reversed,
                diagnostic.source_name,
                diagnostic.strand_id,
                diagnostic.parent_edge,
                diagnostic.rule,
                diagnostic.graph_error,
            ),
            Self::MissingBoundaryPcurve(edge) => {
                write!(formatter, "叶子面边界 {edge:?} 缺少精确 p-curve")
            }
            Self::BoundaryResidual => formatter.write_str("叶子面边界交点未通过三维残差认证"),
            Self::MissingBoundaryCut(diagnostic) => {
                write!(
                    formatter,
                    "父交线边 {:?}/图边 {:?} 没有内部叶子边界切点（边界 {}，候选 {}，残差拒绝 {}，端点候选 {}，域样本 inside/boundary/outside={}/{}/{}）",
                    diagnostic.parent,
                    diagnostic.graph_edge,
                    diagnostic.boundary_count,
                    diagnostic.candidate_count,
                    diagnostic.residual_rejections,
                    diagnostic.endpoint_candidates,
                    diagnostic.inside_samples,
                    diagnostic.boundary_samples,
                    diagnostic.outside_samples,
                )
            }
            Self::ChainPartition(error) => write!(formatter, "叶子局部交线链重组失败: {error}"),
            Self::AmbiguousBoundaryReuse(edge) => {
                write!(
                    formatter,
                    "图边 {edge:?} 同时匹配多个叶子边界，拒绝歧义复用"
                )
            }
            Self::AmbiguousBoundaryReuseDetailed {
                graph_edge,
                first_brep_edge,
                second_brep_edge,
                first_leaf_face,
                second_leaf_face,
                first_graph_range_bits,
                second_graph_range_bits,
            } => write!(
                formatter,
                "图边 {graph_edge:?} 同时匹配不同叶子边界: first={first_brep_edge:?}/{first_leaf_face:?}@({}, {}), second={second_brep_edge:?}/{second_leaf_face:?}@({}, {})",
                f32::from_bits(first_graph_range_bits[0]),
                f32::from_bits(first_graph_range_bits[1]),
                f32::from_bits(second_graph_range_bits[0]),
                f32::from_bits(second_graph_range_bits[1]),
            ),
            Self::BoundaryReuseResidual {
                graph_edge,
                brep_edge,
                vertex,
                graph_parameter_bits,
                residual_bits,
                budget_bits,
                reversed,
            } => write!(
                formatter,
                "边界复用端点未通过三维残差认证: graph_edge={graph_edge:?}, brep_edge={brep_edge:?}, vertex={vertex:?}, graph_parameter={}, residual={}, budget={}, reversed={reversed}",
                f32::from_bits(*graph_parameter_bits),
                f32::from_bits(*residual_bits),
                f32::from_bits(*budget_bits),
            ),
            Self::WholeBoundaryOverlapFailed(diagnostic) => write!(
                formatter,
                "整段叶子边界重合未通过认证: source_face={:?}, candidate_count={}, diagnostic_samples={:?}",
                diagnostic.source_face, diagnostic.candidate_count, diagnostic.candidates,
            ),
            Self::BoundaryRoutingUnresolved {
                cut,
                overlap,
                partitioned_chain_count,
                partition_graph_edge,
            } => write!(
                formatter,
                "叶子边界路由未收敛: parent={:?}, graph_edge={:?}, boundary_count={}, intersection_candidates={}, residual_rejections={}, minimum_residual={:?}/budget={:?}, minimum_residual_witness={:?}/{:?}@{:?}/{:?}, endpoint_candidates={}, domain_samples={}/{}/{}, overlap_candidates={}, overlap_samples={:?}, partitioned_chain_count={:?}, partition_graph_edge={:?}",
                cut.parent,
                cut.graph_edge,
                cut.boundary_count,
                cut.candidate_count,
                cut.residual_rejections,
                cut.minimum_residual_bits.map(f32::from_bits),
                cut.minimum_residual_budget_bits.map(f32::from_bits),
                cut.minimum_residual_graph_edge,
                cut.minimum_residual_boundary_edge,
                cut.minimum_residual_graph_parameter_bits
                    .map(f32::from_bits),
                cut.minimum_residual_boundary_parameter_bits
                    .map(f32::from_bits),
                cut.endpoint_candidates,
                cut.inside_samples,
                cut.boundary_samples,
                cut.outside_samples,
                overlap.candidate_count,
                overlap
                    .candidates
                    .iter()
                    .filter(|candidate| {
                        cut.minimum_residual_graph_edge == Some(candidate.graph_edge)
                            || cut.minimum_residual_boundary_edge == Some(candidate.brep_edge)
                    })
                    .take(8)
                    .collect::<Vec<_>>(),
                partitioned_chain_count,
                partition_graph_edge,
            ),
            Self::BoundaryReuseSplit(error) => write!(formatter, "边界复用拓扑切边失败: {error}"),
            Self::BoundaryReuseSplitDetailed(diagnostic) => write!(
                formatter,
                "边界复用拓扑切边失败: edge={:?}, edge_range=({}, {}), candidates={:?}, adjacent={:?}, matched_rule={:?}, error={}",
                diagnostic.brep_edge,
                f32::from_bits(diagnostic.edge_range_bits[0]),
                f32::from_bits(diagnostic.edge_range_bits[1]),
                diagnostic.candidates,
                diagnostic.adjacent,
                diagnostic.matched_rule,
                diagnostic.error,
            ),
            Self::BoundaryReuseChildRemap {
                brep_edge,
                requested_range_bits,
                candidate_range_bits,
            } => write!(
                formatter,
                "边界复用切边后的区间映射不唯一: edge={brep_edge:?}, requested=({}, {}), candidates={:?}",
                f32::from_bits(requested_range_bits[0]),
                f32::from_bits(requested_range_bits[1]),
                candidate_range_bits
                    .iter()
                    .map(|range| [f32::from_bits(range[0]), f32::from_bits(range[1])])
                    .collect::<Vec<_>>(),
            ),
            Self::Graph(error) => write!(formatter, "叶子边界细分后的交线图无效: {error}"),
        }
    }
}
