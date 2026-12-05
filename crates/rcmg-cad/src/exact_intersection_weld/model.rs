//! 焊接结果、稳定身份与完整错误数据；不承载焊接事务。
use super::*;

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
