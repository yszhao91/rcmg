//! 开放交线端点恢复的结构化诊断协议与文本投影。

use core::fmt;
use rcmg_topo::{EdgeId, FaceId, ParameterFaceLocation};

use crate::{IntersectionFaceRef, IntersectionNodeId};

/// 三维交线生成曲面参数曲线时的失败阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IntersectionProjectionStage {
    /// 调用方提供了非法端点容差。
    InvalidEndpointTolerance,
    /// 曲线起点与已恢复的拓扑锚点不一致。
    StartEndpointAnchor,
    /// 曲线终点与已恢复的拓扑锚点不一致。
    EndEndpointAnchor,
    /// 参数曲线无法在起始参数求值。
    PCurveStartEvaluation,
    /// 参数曲线无法在终止参数求值。
    PCurveEndEvaluation,
    /// 起始拓扑锚点无法反参数化到曲面。
    StartAnchorInverse,
    /// 终止拓扑锚点无法反参数化到曲面。
    EndAnchorInverse,
    /// 曲线样本无法反参数化到曲面。
    CurveSampleInverse,
    /// 曲线样本的曲面回代残差超限。
    CurveSampleResidual,
    /// 参数曲线端点无法重写为已认证锚点。
    EndpointRewrite,
}

/// 交线投影失败的确定性数值快照。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IntersectionProjectionDiagnostic {
    /// 失败发生的投影阶段。
    pub stage: IntersectionProjectionStage,
    /// 相关曲线参数的 IEEE 754 位级快照。
    pub parameter_bits: Option<u32>,
    /// 相关三维点的 IEEE 754 位级快照。
    pub point_bits: Option<[u32; 3]>,
    /// 实测三维残差的 IEEE 754 位级快照。
    pub residual_bits: Option<u32>,
    /// 当前阶段允许预算的 IEEE 754 位级快照。
    pub tolerance_bits: u32,
}

/// 开放链发生边界恢复的端点方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenChainEndpoint {
    /// 有向链起点。
    Start,
    /// 有向链终点。
    End,
}

/// 开放链端点超出边界恢复带时的结构化诊断。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoundaryResidualDiagnostic {
    /// 产生交线的源操作数面。
    pub source_face: IntersectionFaceRef,
    /// 当前尝试恢复到的目标叶子面。
    pub target_face: FaceId,
    /// 开放交线端点对应的交点图节点。
    pub node: IntersectionNodeId,
    /// 端点位于有向开放链的起点或终点。
    pub endpoint: OpenChainEndpoint,
    /// 待恢复三维点的 IEEE 754 位级快照。
    pub point_bits: [u32; 3],
    /// 三维空间中距离最近的目标面边界边。
    pub boundary_edge: EdgeId,
    /// 最近三维边界点在边参数域内的参数位级快照。
    pub boundary_parameter_bits: u32,
    /// 最近三维边界点的 IEEE 754 位级快照。
    pub boundary_point_bits: [u32; 3],
    /// 点投影到目标面的参数坐标位级快照。
    pub surface_uv_bits: Option<[u32; 2]>,
    /// 使用投影参数重新求值得到的三维点位级快照。
    pub surface_point_bits: Option<[u32; 3]>,
    /// 原始点与曲面重求值点之间的三维残差位级快照。
    pub surface_residual_bits: Option<u32>,
    /// 投影点及其链内外邻域在目标面参数域内的位置分类。
    pub domain_locations: Option<[ParameterFaceLocation; 3]>,
    /// 参数空间中距离投影点最近的边界边。
    pub parameter_boundary_edge: Option<EdgeId>,
    /// 最近参数边界点对应的边参数位级快照。
    pub parameter_boundary_parameter_bits: Option<u32>,
    /// 投影点到最近参数边界的二维距离位级快照。
    pub parameter_boundary_uv_distance_bits: Option<u32>,
    /// 最近参数边界点映射到三维边曲线后的坐标位级快照。
    pub parameter_boundary_curve_point_bits: Option<[u32; 3]>,
    /// 参数边界映射点与待恢复点之间的三维残差位级快照。
    pub parameter_boundary_curve_residual_bits: Option<u32>,
    /// 最终采用的最近边界距离位级快照。
    pub distance_bits: u32,
    /// 本次边界恢复允许的最大距离位级快照。
    pub limit_bits: u32,
}

pub(super) fn format_boundary_residual(
    formatter: &mut fmt::Formatter<'_>,
    message: &str,
    diagnostic: &BoundaryResidualDiagnostic,
) -> fmt::Result {
    write!(
        formatter,
        "{message}: source={:?}, leaf={:?}, endpoint={:?}, node={:?}, point={:?}, nearest_edge={:?}, boundary_parameter={}, boundary_point={:?}, surface_uv={:?}, surface_point={:?}, surface_residual={:?}, domain_locations={:?}, parameter_boundary_edge={:?}, parameter_boundary_parameter={:?}, parameter_boundary_uv_distance={:?}, parameter_boundary_curve_point={:?}, parameter_boundary_curve_residual={:?}, 最近残差={}, 上限={}",
        diagnostic.source_face,
        diagnostic.target_face,
        diagnostic.endpoint,
        diagnostic.node,
        vector3(diagnostic.point_bits),
        diagnostic.boundary_edge,
        f32::from_bits(diagnostic.boundary_parameter_bits),
        vector3(diagnostic.boundary_point_bits),
        diagnostic.surface_uv_bits.map(vector2),
        diagnostic.surface_point_bits.map(vector3),
        diagnostic.surface_residual_bits.map(f32::from_bits),
        diagnostic.domain_locations,
        diagnostic.parameter_boundary_edge,
        diagnostic.parameter_boundary_parameter_bits.map(f32::from_bits),
        diagnostic.parameter_boundary_uv_distance_bits.map(f32::from_bits),
        diagnostic.parameter_boundary_curve_point_bits.map(vector3),
        diagnostic.parameter_boundary_curve_residual_bits.map(f32::from_bits),
        f32::from_bits(diagnostic.distance_bits),
        f32::from_bits(diagnostic.limit_bits),
    )
}

pub(super) fn format_projection_diagnostic(
    formatter: &mut fmt::Formatter<'_>,
    message: &str,
    diagnostic: &IntersectionProjectionDiagnostic,
) -> fmt::Result {
    write!(
        formatter,
        "{message}: stage={:?}, parameter={:?}, point={:?}, residual={:?}, tolerance={}",
        diagnostic.stage,
        diagnostic.parameter_bits.map(f32::from_bits),
        diagnostic.point_bits.map(vector3),
        diagnostic.residual_bits.map(f32::from_bits),
        f32::from_bits(diagnostic.tolerance_bits),
    )
}

fn vector2(bits: [u32; 2]) -> [f32; 2] {
    bits.map(f32::from_bits)
}

fn vector3(bits: [u32; 3]) -> [f32; 3] {
    bits.map(f32::from_bits)
}
