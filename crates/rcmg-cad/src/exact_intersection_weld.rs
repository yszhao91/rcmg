//! 两个已追加操作数之间按全局交线图 ID 焊接重复交边和端点。

mod edge_replacement;

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use core::fmt;
use rcmg_topo::{BRepTopology, EdgeId, PCurveError, VertexId, evaluate_curve};

use crate::{
    BRepAppendMap, ExactIntersectionEdge, ExactIntersectionGraph, IntersectionEdgeId,
    ExactSurfaceParameterError, IntersectionOperand, MaterializedIntersectionEdge,
    exact_numeric_tolerance::accumulated_tolerance_budget,
};
use edge_replacement::{EdgeReplacement, apply_edge_replacements};

/// 一条已焊接交线边的稳定映射。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeldedIntersectionEdge {
    /// 全局交线图边。
    pub graph_edge: IntersectionEdgeId,
    /// 结果中保留的规范边。
    pub canonical_edge: EdgeId,
    /// 被规范边替代的工具体边。
    pub replaced_edge: EdgeId,
    /// 结果中保留的规范起点。
    pub canonical_start: VertexId,
    /// 结果中保留的规范终点。
    pub canonical_end: VertexId,
}

/// 焊接过程中消费实体化参数映射的具体阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionWeldMappingStage {
    /// 逐点验证权威图曲线与 B-Rep 曲线一致。
    GeometrySample,
    /// 恢复图方向起点对应的拓扑顶点。
    StartEndpoint,
    /// 恢复图方向终点对应的拓扑顶点。
    EndEndpoint,
    /// 组合保留边的参数对应。
    ReplacementTarget,
    /// 组合待替换边的参数对应。
    ReplacementSource,
}

/// 交线焊接错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionWeldError {
    /// 容差或拓扑无效。
    InvalidInput,
    /// 焊接容差不是有限正数。
    InvalidTolerance,
    /// 物化后的 B-Rep 在焊接前已经无效。
    InvalidInputTopology,
    /// 权威交线图在焊接前已经无效。
    InvalidInputGraph,
    /// 图边没有形成目标体与一个工具体之间的配对。
    InvalidOperandPair(IntersectionEdgeId),
    /// 图参数无法通过实体化记录映射到 B-Rep 参数。
    InvalidMappingParameter {
        /// 权威交线图边。
        graph_edge: IntersectionEdgeId,
        /// 映射目标 B-Rep 边。
        brep_edge: EdgeId,
        /// 参数映射被消费的阶段。
        stage: ExactIntersectionWeldMappingStage,
        /// 无法映射的图参数浮点位表示。
        parameter_bits: u32,
        /// 当前实体化映射图区间的浮点位表示。
        mapping_range_bits: [u32; 2],
    },
    /// 实体化记录的图端点没有映射到 B-Rep 边端点。
    MappingParameterNotEndpoint {
        /// 权威交线图边。
        graph_edge: IntersectionEdgeId,
        /// 映射目标 B-Rep 边。
        brep_edge: EdgeId,
        /// 非端点参数的浮点位表示。
        parameter_bits: u32,
        /// B-Rep 边参数域端点的浮点位表示。
        edge_range_bits: [u32; 2],
    },
    /// 两侧映射无法组成具有两个不同端点的边替换参数对应。
    InsufficientParameterCorrespondence {
        /// 权威交线图边。
        graph_edge: IntersectionEdgeId,
        /// 待替换的工具侧 B-Rep 边。
        source: EdgeId,
        /// 保留的目标侧 B-Rep 边。
        target: EdgeId,
    },
    /// 某条图边在一个操作数中没有唯一实体化记录。
    MissingOrDuplicateMapping(IntersectionEdgeId),
    /// 追加映射引用失效。
    InvalidAppendMap,
    /// 两份实体化曲线的身份、参数域或几何不一致。
    InconsistentGeometry {
        /// 发生失配的全局交线图边。
        graph_edge: IntersectionEdgeId,
        /// 发生失配的 B-Rep 边。
        brep_edge: EdgeId,
        /// 发生失配的操作数。
        operand: IntersectionOperand,
        /// 可供命令层恢复建议使用的精确失配规则。
        mismatch: ExactIntersectionWeldGeometryMismatch,
    },
    /// 同一工具体顶点被要求映射到不同规范顶点。
    ConflictingVertexMap(VertexId),
    /// 焊接结果拓扑不一致。
    InvalidResultTopology,
    /// 顶点替换会把一条超出误差预算的实体边坍缩为点。
    InvalidVertexCollapse {
        /// 将被错误坍缩的边。
        edge: EdgeId,
        /// 原始起点。
        source_start: VertexId,
        /// 原始终点。
        source_end: VertexId,
        /// 两端共同映射到的目标点。
        target: VertexId,
        /// 原始端点距离位模式。
        residual_bits: u32,
        /// 允许误差位模式。
        tolerance_bits: u32,
    },
    /// 工具面 p-curve 无法迁移到规范边参数域。
    PCurveReparameterization {
        /// 对应的全局交线图边。
        graph_edge: IntersectionEdgeId,
        /// 被替换的工具边。
        source_edge: EdgeId,
        /// 保留的规范边。
        target_edge: EdgeId,
        /// p-curve 迁移失败的具体领域原因。
        error: PCurveWeldFailure,
        /// 失败发生在 p-curve 焊接协议的哪个阶段。
        stage: PCurveWeldStage,
    },
}

/// p-curve 焊接失败的领域原因，避免把曲面投影错误伪装成曲线错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PCurveWeldFailure {
    /// 二维参数曲线求值、重参数化或端点修复失败。
    Curve(PCurveError),
    /// 权威端点写回参数曲线时的平面锚定错误。
    EndpointAnchor(crate::PlanarPCurveError),
    /// 三维边界点无法投影到承载 p-curve 的曲面。
    SurfaceParameter(ExactSurfaceParameterError),
    /// 投影参数回代三维曲面后超出累计误差证书。
    SurfaceCertificate {
        /// 三维残差的浮点位模式。
        residual_bits: u32,
        /// 允许误差的浮点位模式。
        tolerance_bits: u32,
    },
}

impl fmt::Display for PCurveWeldFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Curve(error) => error.fmt(formatter),
            Self::EndpointAnchor(error) => error.fmt(formatter),
            Self::SurfaceParameter(error) => error.fmt(formatter),
            Self::SurfaceCertificate {
                residual_bits,
                tolerance_bits,
            } => write!(
                formatter,
                "曲面回代残差 {:?} 超过累计误差 {:?}",
                f32::from_bits(*residual_bits),
                f32::from_bits(*tolerance_bits)
            ),
        }
    }
}

/// 工具侧 p-curve 迁移到规范边时的可恢复诊断阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PCurveWeldStage {
    /// 合成两侧边参数对应关系。
    CurveReparameterization,
    /// 从目标面建立参数化。
    FaceParameterization,
    /// 投影规范边起点。
    StartProjection,
    /// 投影规范边终点。
    EndProjection,
    /// 计算迁移后 p-curve 起点。
    StartEvaluation,
    /// 计算迁移后 p-curve 终点。
    EndEvaluation,
    /// 验证起点二维/三维一致性证书。
    StartCertification,
    /// 验证终点二维/三维一致性证书。
    EndCertification,
    /// 把权威端点写回 p-curve。
    EndpointAnchoring,
}

impl fmt::Display for ExactIntersectionWeldError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("交线焊接输入无效"),
            Self::InvalidTolerance => formatter.write_str("交线焊接容差无效"),
            Self::InvalidInputTopology => formatter.write_str("交线焊接前的 B-Rep 拓扑无效"),
            Self::InvalidInputGraph => formatter.write_str("交线焊接前的权威交线图无效"),
            Self::InvalidOperandPair(edge) => {
                write!(formatter, "图边 {edge:?} 没有形成目标体与工具体配对")
            }
            Self::InvalidMappingParameter {
                graph_edge,
                brep_edge,
                stage,
                parameter_bits,
                mapping_range_bits,
            } => write!(
                formatter,
                "图边 {graph_edge:?} 到 B-Rep 边 {brep_edge:?} 的参数映射在 {stage:?} 阶段无效: parameter={}, mapping_range=({}, {})",
                f32::from_bits(*parameter_bits),
                f32::from_bits(mapping_range_bits[0]),
                f32::from_bits(mapping_range_bits[1]),
            ),
            Self::MappingParameterNotEndpoint {
                graph_edge,
                brep_edge,
                parameter_bits,
                edge_range_bits,
            } => write!(
                formatter,
                "图边 {graph_edge:?} 在 B-Rep 边 {brep_edge:?} 上映射到非端点参数 {}，边域为 ({}, {})",
                f32::from_bits(*parameter_bits),
                f32::from_bits(edge_range_bits[0]),
                f32::from_bits(edge_range_bits[1]),
            ),
            Self::InsufficientParameterCorrespondence {
                graph_edge,
                source,
                target,
            } => write!(
                formatter,
                "图边 {graph_edge:?} 的边替换 {source:?}->{target:?} 缺少两个可表示参数端点"
            ),
            Self::MissingOrDuplicateMapping(edge_id) => {
                write!(formatter, "图边 {:?} 缺少唯一双侧实体化映射", edge_id)
            }
            Self::InvalidAppendMap => formatter.write_str("交线焊接追加映射失效"),
            Self::InconsistentGeometry {
                graph_edge,
                brep_edge,
                operand,
                mismatch,
            } => {
                write!(
                    formatter,
                    "图边 {:?} 在 {:?} 操作数的 B-Rep 边 {:?} 上几何不一致: {:?}",
                    graph_edge, operand, brep_edge, mismatch
                )
            }
            Self::ConflictingVertexMap(vertex_id) => {
                write!(formatter, "工具顶点 {:?} 存在冲突焊接目标", vertex_id)
            }
            Self::InvalidResultTopology => formatter.write_str("交线焊接结果拓扑不一致"),
            Self::InvalidVertexCollapse {
                edge,
                source_start,
                source_end,
                target,
                residual_bits,
                tolerance_bits,
            } => write!(
                formatter,
                "边 {edge:?} 的端点 {source_start:?}/{source_end:?} 同时映射到 {target:?}，但距离 {:?} 超过坍缩预算 {:?}",
                f32::from_bits(*residual_bits),
                f32::from_bits(*tolerance_bits),
            ),
            Self::PCurveReparameterization {
                graph_edge,
                source_edge,
                target_edge,
                error,
                stage,
            } => write!(
                formatter,
                "图边 {graph_edge:?} 的工具 p-curve 无法从 {source_edge:?} 迁移到 {target_edge:?}（阶段 {stage:?}）: {error}"
            ),
        }
    }
}

/// 实体化交边无法焊接时被破坏的具体几何不变量。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactIntersectionWeldGeometryMismatch {
    /// 图边、父边、链、面或操作数身份不一致。
    MappingIdentity,
    /// 映射声明的图参数区间与权威图边不同。
    GraphParameterRange {
        /// 映射记录声明的参数范围位模式。
        mapped: [u32; 2],
        /// 权威交线图边的参数范围位模式。
        expected: [u32; 2],
    },
    /// 映射声明的 B-Rep 参数区间与实体边不同。
    BrepParameterRange {
        /// 映射记录声明的参数范围位模式。
        mapped: [u32; 2],
        /// B-Rep 边的参数范围位模式。
        expected: [u32; 2],
    },
    /// 图曲线与 B-Rep 曲线在确定性参数位置超差。
    CurveSample {
        /// 采样比例的浮点位模式。
        fraction_bits: u32,
        /// 三维曲线残差的浮点位模式。
        residual_bits: u32,
        /// 允许容差的浮点位模式。
        tolerance_bits: u32,
    },
    /// 图起点与映射后的 B-Rep 起点超差。
    StartVertex {
        /// 起点残差的浮点位模式。
        residual_bits: u32,
        /// 允许容差的浮点位模式。
        tolerance_bits: u32,
    },
    /// 图终点与映射后的 B-Rep 终点超差。
    EndVertex {
        /// 终点残差的浮点位模式。
        residual_bits: u32,
        /// 允许容差的浮点位模式。
        tolerance_bits: u32,
    },
}

/// 按全局交线图身份事务式焊接目标体和工具体的重复交边。
pub fn weld_materialized_intersections(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    target_append: &BRepAppendMap,
    tool_append: &BRepAppendMap,
    target_edges: &[MaterializedIntersectionEdge],
    tool_edges: &[MaterializedIntersectionEdge],
    tolerance: f32,
) -> Result<Vec<WeldedIntersectionEdge>, ExactIntersectionWeldError> {
    weld_materialized_intersections_with_exclusions(
        topology,
        graph,
        target_append,
        tool_append,
        target_edges,
        tool_edges,
        &[],
        &[],
        tolerance,
    )
}

/// 按操作数参数域排除证据焊接公共交线；无证据的缺失映射仍是硬错误。
#[allow(clippy::too_many_arguments)]
pub(crate) fn weld_materialized_intersections_with_exclusions(
    topology: &mut BRepTopology,
    graph: &ExactIntersectionGraph,
    target_append: &BRepAppendMap,
    tool_append: &BRepAppendMap,
    target_edges: &[MaterializedIntersectionEdge],
    tool_edges: &[MaterializedIntersectionEdge],
    target_exclusions: &[crate::ExcludedOperandIntersectionEdge],
    tool_exclusions: &[crate::ExcludedOperandIntersectionEdge],
    tolerance: f32,
) -> Result<Vec<WeldedIntersectionEdge>, ExactIntersectionWeldError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactIntersectionWeldError::InvalidTolerance);
    }
    if let Err(error) = topology.validate() {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!("RCMG weld input topology validation failure: {error}");
        }
        return Err(ExactIntersectionWeldError::InvalidInputTopology);
    }
    if let Err(error) = graph.validate() {
        #[cfg(feature = "std")]
        if crate::exact_boolean_trace::enabled() {
            eprintln!("RCMG weld input graph validation failure: {error}");
        }
        return Err(ExactIntersectionWeldError::InvalidInputGraph);
    }
    let mut candidate = topology.clone();
    let mut edge_replacements = Vec::<EdgeReplacement>::new();
    let mut vertex_replacements = Vec::<(VertexId, VertexId)>::new();
    let mut welded = Vec::with_capacity(graph.edges.len());
    for graph_edge in &graph.edges {
        let tool_operand = match (
            graph_edge.first_face.operand,
            graph_edge.second_face.operand,
        ) {
            (IntersectionOperand::Target, operand @ IntersectionOperand::Tool(_))
            | (operand @ IntersectionOperand::Tool(_), IntersectionOperand::Target) => operand,
            _ => return Err(ExactIntersectionWeldError::InvalidOperandPair(graph_edge.id)),
        };
        let target_mapping = unique_mapping_or_excluded(
            target_edges,
            target_exclusions,
            graph_edge.id,
            IntersectionOperand::Target,
        )?;
        let tool_mapping = unique_mapping_or_excluded(
            tool_edges,
            tool_exclusions,
            graph_edge.id,
            tool_operand,
        )?;
        let (Some(target_mapping), Some(tool_mapping)) = (target_mapping, tool_mapping) else {
            continue;
        };
        let target_local = target_mapping.brep_edge;
        let tool_local = tool_mapping.brep_edge;
        let target_edge = *target_append
            .edges
            .get(target_local.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
        let tool_edge = *tool_append
            .edges
            .get(tool_local.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
        let target = candidate
            .edges
            .get(target_edge.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?
            .clone();
        let tool = candidate
            .edges
            .get(tool_edge.0)
            .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?
            .clone();
        validate_mapping(
            &candidate,
            graph_edge,
            target_edge,
            target_mapping,
            tolerance,
        )?;
        validate_mapping(&candidate, graph_edge, tool_edge, tool_mapping, tolerance)?;
        let (target_start, target_end) = graph_order_vertices(&target, target_mapping)?;
        let (tool_start, tool_end) = graph_order_vertices(&tool, tool_mapping)?;
        add_vertex_replacement(
            &mut vertex_replacements,
            &candidate,
            tool_start,
            target_start,
            tolerance,
        )?;
        add_vertex_replacement(
            &mut vertex_replacements,
            &candidate,
            tool_end,
            target_end,
            tolerance,
        )?;
        edge_replacements.push(EdgeReplacement::compose(
            graph_edge,
            tool_edge,
            target_edge,
            target_mapping,
            tool_mapping,
            tolerance,
        )?);
        welded.push(WeldedIntersectionEdge {
            graph_edge: graph_edge.id,
            canonical_edge: target_edge,
            replaced_edge: tool_edge,
            canonical_start: target.start_vertex,
            canonical_end: target.end_vertex,
        });
    }
    apply_vertex_replacements(&mut candidate, &vertex_replacements, tolerance)?;
    apply_edge_replacements(&mut candidate, &edge_replacements, tolerance)?;
    if let Err(error) = candidate.validate() {
        if std::env::var_os("RCMG_TRACE_WELD_TOPOLOGY").is_some() {
            std::eprintln!("RCMG weld candidate validation failure: {error}");
        }
        return Err(ExactIntersectionWeldError::InvalidResultTopology);
    }
    *topology = candidate;
    Ok(welded)
}

fn unique_mapping_or_excluded<'a>(
    mappings: &'a [MaterializedIntersectionEdge],
    exclusions: &[crate::ExcludedOperandIntersectionEdge],
    graph_edge: IntersectionEdgeId,
    expected_operand: IntersectionOperand,
) -> Result<Option<&'a MaterializedIntersectionEdge>, ExactIntersectionWeldError> {
    let values = mappings
        .iter()
        .filter(|mapping| mapping.graph_edge == graph_edge)
        .collect::<Vec<_>>();
    match values.as_slice() {
        [mapping] => Ok(Some(*mapping)),
        [] if exclusions
            .iter()
            .any(|exclusion| {
                exclusion.graph_edge == graph_edge
                    && exclusion.source_face.operand == expected_operand
            }) => Ok(None),
        _ => Err(ExactIntersectionWeldError::MissingOrDuplicateMapping(
            graph_edge,
        )),
    }
}

fn validate_mapping(
    topology: &BRepTopology,
    graph_edge: &ExactIntersectionEdge,
    edge_id: EdgeId,
    mapping: &MaterializedIntersectionEdge,
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    let edge = topology
        .edges
        .get(edge_id.0)
        .ok_or(ExactIntersectionWeldError::InvalidAppendMap)?;
    if mapping.graph_edge != graph_edge.id
        || mapping.parent_edge != graph_edge.parent_edge
        || mapping.strand_id != graph_edge.strand_id
        || mapping.first_face != graph_edge.first_face
        || mapping.second_face != graph_edge.second_face
        || mapping.operand != mapping.source_face.operand
        || (mapping.source_face != graph_edge.first_face
            && mapping.source_face != graph_edge.second_face)
    {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::MappingIdentity,
        ));
    }
    if !same_range(
        mapping.graph_subrange,
        graph_edge.parameter_range,
        tolerance,
    ) {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::GraphParameterRange {
                mapped: range_bits(mapping.graph_subrange),
                expected: range_bits(graph_edge.parameter_range),
            },
        ));
    }
    if !same_range(mapping.brep_subrange, edge.parameter_range, tolerance) {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::BrepParameterRange {
                mapped: range_bits(mapping.brep_subrange),
                expected: range_bits(edge.parameter_range),
            },
        ));
    }
    for fraction in [0.0_f32, 0.25, 0.5, 0.75, 1.0] {
        let graph_parameter = lerp(mapping.graph_subrange, fraction);
        let brep_parameter = mapping
            .brep_parameter_from_graph(graph_parameter)
            .ok_or(ExactIntersectionWeldError::InvalidMappingParameter {
                graph_edge: graph_edge.id,
                brep_edge: edge_id,
                stage: ExactIntersectionWeldMappingStage::GeometrySample,
                parameter_bits: graph_parameter.to_bits(),
                mapping_range_bits: range_bits(mapping.graph_subrange),
            })?;
        let graph_point = graph_edge.curve.evaluate(graph_parameter);
        let brep_point = evaluate_curve(&edge.curve, brep_parameter);
        let residual = (graph_point - brep_point).length();
        let sample_tolerance = accumulated_tolerance_budget(
            0.0,
            tolerance,
            graph_point,
            brep_point,
        )
        .ok_or(ExactIntersectionWeldError::InvalidInput)?;
        if residual > sample_tolerance {
            #[cfg(feature = "std")]
            if crate::exact_boolean_trace::enabled() {
                let graph_kind = match graph_edge.curve {
                    crate::ExactIntersectionCurve3::Line(_) => "line",
                    crate::ExactIntersectionCurve3::Circle(_) => "circle",
                    crate::ExactIntersectionCurve3::Ellipse(_) => "ellipse",
                    crate::ExactIntersectionCurve3::Spline(_) => "spline",
                };
                eprintln!(
                    "RCMG weld curve mismatch: graph_edge={:?}, graph_kind={graph_kind}, graph_range={:?}, brep_kind={:?}, brep_range={:?}, reversed={}, fraction={fraction:?}, graph_parameter={graph_parameter:?}, brep_parameter={brep_parameter:?}, graph_point={graph_point:?}, brep_point={brep_point:?}, residual={residual:?}, tolerance={sample_tolerance:?}",
                    graph_edge.id,
                    mapping.graph_subrange,
                    crate::exact_brep_diagnostics::curve_kind(&edge.curve),
                    mapping.brep_subrange,
                    mapping.reversed,
                );
            }
            return Err(inconsistent(
                mapping,
                ExactIntersectionWeldGeometryMismatch::CurveSample {
                    fraction_bits: fraction.to_bits(),
                    residual_bits: residual.to_bits(),
                    tolerance_bits: sample_tolerance.to_bits(),
                },
            ));
        }
    }
    let (start_vertex, end_vertex) = graph_order_vertices(edge, mapping)?;
    let start = &topology.vertices[start_vertex.0];
    let end = &topology.vertices[end_vertex.0];
    let graph_start = graph_edge.curve.evaluate(mapping.graph_subrange.0);
    let graph_end = graph_edge.curve.evaluate(mapping.graph_subrange.1);
    let start_residual = (start.point - graph_start).length();
    let start_tolerance = accumulated_tolerance_budget(
        0.0,
        tolerance.max(start.tolerance),
        start.point,
        graph_start,
    )
    .ok_or(ExactIntersectionWeldError::InvalidInput)?;
    if start_residual > start_tolerance {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::StartVertex {
                residual_bits: start_residual.to_bits(),
                tolerance_bits: start_tolerance.to_bits(),
            },
        ));
    }
    let end_residual = (end.point - graph_end).length();
    let end_tolerance = accumulated_tolerance_budget(
        0.0,
        tolerance.max(end.tolerance),
        end.point,
        graph_end,
    )
    .ok_or(ExactIntersectionWeldError::InvalidInput)?;
    if end_residual > end_tolerance {
        return Err(inconsistent(
            mapping,
            ExactIntersectionWeldGeometryMismatch::EndVertex {
                residual_bits: end_residual.to_bits(),
                tolerance_bits: end_tolerance.to_bits(),
            },
        ));
    }
    Ok(())
}

fn graph_order_vertices(
    edge: &rcmg_topo::BRepEdge,
    mapping: &MaterializedIntersectionEdge,
) -> Result<(VertexId, VertexId), ExactIntersectionWeldError> {
    let start_stage = ExactIntersectionWeldMappingStage::StartEndpoint;
    let end_stage = ExactIntersectionWeldMappingStage::EndEndpoint;
    let start_parameter = mapping
        .brep_parameter_from_graph(mapping.graph_subrange.0)
        .ok_or(ExactIntersectionWeldError::InvalidMappingParameter {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            stage: start_stage,
            parameter_bits: mapping.graph_subrange.0.to_bits(),
            mapping_range_bits: range_bits(mapping.graph_subrange),
        })?;
    let end_parameter = mapping
        .brep_parameter_from_graph(mapping.graph_subrange.1)
        .ok_or(ExactIntersectionWeldError::InvalidMappingParameter {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            stage: end_stage,
            parameter_bits: mapping.graph_subrange.1.to_bits(),
            mapping_range_bits: range_bits(mapping.graph_subrange),
        })?;
    Ok((
        vertex_for_parameter(edge, mapping, start_parameter, start_stage)?,
        vertex_for_parameter(edge, mapping, end_parameter, end_stage)?,
    ))
}

fn vertex_for_parameter(
    edge: &rcmg_topo::BRepEdge,
    mapping: &MaterializedIntersectionEdge,
    parameter: f32,
    stage: ExactIntersectionWeldMappingStage,
) -> Result<VertexId, ExactIntersectionWeldError> {
    if !parameter.is_finite()
        || !edge.parameter_range.0.is_finite()
        || !edge.parameter_range.1.is_finite()
    {
        return Err(ExactIntersectionWeldError::InvalidMappingParameter {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            stage,
            parameter_bits: parameter.to_bits(),
            mapping_range_bits: range_bits(mapping.graph_subrange),
        });
    }
    let start_distance = (parameter - edge.parameter_range.0).abs();
    let end_distance = (parameter - edge.parameter_range.1).abs();
    let scale = parameter
        .abs()
        .max(edge.parameter_range.0.abs())
        .max(edge.parameter_range.1.abs())
        .max(1.0);
    let slack = f32::EPSILON * scale * 16.0;
    if start_distance <= end_distance && start_distance <= slack {
        Ok(edge.start_vertex)
    } else if end_distance <= slack {
        Ok(edge.end_vertex)
    } else {
        Err(ExactIntersectionWeldError::MappingParameterNotEndpoint {
            graph_edge: mapping.graph_edge,
            brep_edge: mapping.brep_edge,
            parameter_bits: parameter.to_bits(),
            edge_range_bits: range_bits(edge.parameter_range),
        })
    }
}

fn same_range(first: (f32, f32), second: (f32, f32), tolerance: f32) -> bool {
    (first.0 - second.0).abs() <= tolerance && (first.1 - second.1).abs() <= tolerance
}

fn range_bits(range: (f32, f32)) -> [u32; 2] {
    [range.0.to_bits(), range.1.to_bits()]
}

fn inconsistent(
    mapping: &MaterializedIntersectionEdge,
    mismatch: ExactIntersectionWeldGeometryMismatch,
) -> ExactIntersectionWeldError {
    ExactIntersectionWeldError::InconsistentGeometry {
        graph_edge: mapping.graph_edge,
        brep_edge: mapping.brep_edge,
        operand: mapping.operand,
        mismatch,
    }
}

fn lerp(range: (f32, f32), fraction: f32) -> f32 {
    range.0 + (range.1 - range.0) * fraction
}

fn add_vertex_replacement(
    replacements: &mut Vec<(VertexId, VertexId)>,
    topology: &BRepTopology,
    source: VertexId,
    target: VertexId,
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    if let Some(existing_index) = replacements.iter().position(|item| item.0 == source) {
        let existing_target = replacements[existing_index].1;
        if existing_target != target {
            let existing_vertex = topology
                .vertices
                .get(existing_target.0)
                .ok_or(ExactIntersectionWeldError::ConflictingVertexMap(source))?;
            let candidate_vertex = topology
                .vertices
                .get(target.0)
                .ok_or(ExactIntersectionWeldError::ConflictingVertexMap(source))?;
            let allowed_distance = accumulated_tolerance_budget(
                existing_vertex.tolerance.max(candidate_vertex.tolerance),
                tolerance,
                existing_vertex.point,
                candidate_vertex.point,
            )
            .ok_or(ExactIntersectionWeldError::InvalidInput)?;
            if existing_vertex.point.distance(candidate_vertex.point) > allowed_distance {
                return Err(ExactIntersectionWeldError::ConflictingVertexMap(source));
            }

            // 同一图交点可能锚定到几何重合、但尚未拓扑合并的边界顶点。
            // 这里只规范工具顶点的替换目标，不改写目标操作数自身的拓扑结构。
            let canonical = if target.0 < existing_target.0 {
                target
            } else {
                existing_target
            };
            let alias = if canonical == target {
                existing_target
            } else {
                target
            };
            for replacement in replacements.iter_mut() {
                if replacement.1 == alias {
                    replacement.1 = canonical;
                }
            }
            if let Some(alias_replacement) =
                replacements.iter().find(|replacement| replacement.0 == alias)
            {
                if alias_replacement.1 != canonical {
                    return Err(ExactIntersectionWeldError::ConflictingVertexMap(alias));
                }
            } else {
                // 两个目标顶点由同一交线图节点证明等价，记录目标侧别名归一，
                // 使既有微小伪边能够在后续拓扑检查中显式坍缩。
                replacements.push((alias, canonical));
            }
        }
    } else {
        replacements.push((source, target));
    }
    Ok(())
}

fn apply_vertex_replacements(
    topology: &mut BRepTopology,
    replacements: &[(VertexId, VertexId)],
    tolerance: f32,
) -> Result<(), ExactIntersectionWeldError> {
    for edge_index in 0..topology.edges.len() {
        let source_start = topology.edges[edge_index].start_vertex;
        let source_end = topology.edges[edge_index].end_vertex;
        let target_start = replacement_target(replacements, source_start);
        let target_end = replacement_target(replacements, source_end);
        let collapses = source_start != source_end && target_start == target_end;
        if collapses {
            let start = &topology.vertices[source_start.0];
            let end = &topology.vertices[source_end.0];
            let target = &topology.vertices[target_start.0];
            let budget = accumulated_tolerance_budget(
                start
                    .tolerance
                    .max(end.tolerance)
                    .max(target.tolerance),
                tolerance,
                start.point,
                end.point,
            )
            .ok_or(ExactIntersectionWeldError::InvalidInput)?;
            let residual = start.point.distance(end.point);
            if residual > budget {
                return Err(ExactIntersectionWeldError::InvalidVertexCollapse {
                    edge: EdgeId(edge_index),
                    source_start,
                    source_end,
                    target: target_start,
                    residual_bits: residual.to_bits(),
                    tolerance_bits: budget.to_bits(),
                });
            }
        }
        let edge = &mut topology.edges[edge_index];
        edge.start_vertex = target_start;
        edge.end_vertex = target_end;
        edge.degenerate |= collapses;
    }
    for (source, target) in replacements {
        let source_point = topology.vertices[source.0].point;
        let source_tolerance = topology.vertices[source.0].tolerance;
        let target_vertex = &mut topology.vertices[target.0];
        let merge_residual = (target_vertex.point - source_point).length();
        target_vertex.tolerance = target_vertex
            .tolerance
            .max(source_tolerance)
            .max(merge_residual);
    }
    Ok(())
}

fn replacement_target(
    replacements: &[(VertexId, VertexId)],
    source: VertexId,
) -> VertexId {
    replacements
        .iter()
        .find_map(|item| (item.0 == source).then_some(item.1))
        .unwrap_or(source)
}
