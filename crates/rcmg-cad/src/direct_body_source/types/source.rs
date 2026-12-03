//! 来源封套与旧字节合同，解析支撑不在读路径隐式补建。
use super::*;
use serde::{Deserialize, Serialize};

/// 直接平面来源的编码版本。
pub const DIRECT_BODY_SOURCE_VERSION: u32 = 2;

/// 显式解析圆弧来源版本；旧from_brep仍保v2严格合同。
pub const ANALYTIC_DIRECT_BODY_SOURCE_VERSION: u32 = 3;

/// 旧来源读取仍保留原持久表示，通过封装SHA后也不暗中升级。
pub const LEGACY_DIRECT_BODY_SOURCE_VERSION: u32 = 1;

/// 未乘对象变换的原生平面坐标架，保存原始参数域而不隐式归一化。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyPlane {
    /// 局部原点。
    pub origin: [f32; 3],
    /// 原 U 轴。
    pub u_axis: [f32; 3],
    /// 原 V 轴。
    pub v_axis: [f32; 3],
}

/// 权威直接来源；App 可用不可变 Arc 分享给历史和候选。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodySource {
    /// 本来源的结构版本，不代替外层项目版本。
    pub version: u32,
    /// 几何验证容差，使用来源局部长度单位。
    pub tolerance: f32,
    /// 稳定顶点表。
    pub vertices: Vec<DirectBodyVertex>,
    /// 稳定边表；v3允许显式共享解析支撑。
    pub edges: Vec<DirectBodyEdge>,
    /// 有向边界环表。
    pub loops: Vec<DirectBodyLoop>,
    /// 稳定面表；非平面支撑不伪装成Plane。
    pub faces: Vec<DirectBodyFace>,
    /// 开放或闭合壳表。
    pub shells: Vec<DirectBodyShell>,
    /// 闭合实体表。
    pub solids: Vec<DirectBodySolid>,
    /// 面边出现位置的原参数曲线。
    pub pcurves: Vec<DirectBodyPCurve>,
    /// v1必须None且完全省略以保旧payload SHA；v2必须显式声明顶层根。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roots: Option<Vec<DirectBodyElementRef>>,
    /// v3唯一解析曲线支撑表；v1/v2必须省略，旧字节与摘要不变。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub analytic_curves: Option<Vec<DirectBodyAnalyticCurve>>,
    /// v4明确声明的原生Plane支撑；旧1-3必须完全省略。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plane_supports: Option<Vec<DirectBodyPlaneSupport>>,
    /// v4真实Vertex的原生参数关联；不保存第二份world点。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planar_vertex_parameters: Option<Vec<DirectBodyPlanarVertexParameter>>,
    /// v4真实Edge的原生参数关系；旧版本不能隐式补建。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planar_edge_parameters: Option<Vec<DirectBodyPlanarEdgeParameter>>,
}
