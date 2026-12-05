//! 原焊接错误格式化；公开数据与错误分类保持不变。
use super::*;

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
