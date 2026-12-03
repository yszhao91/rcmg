//! 稳定拓扑表，几何仅一处存储；旧wire在独立叶中保真。
use super::*;
use serde::{Deserialize, Serialize};

/// 持久顶点。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyVertex {
    /// 外部提供且不复用的稳定 ID。
    pub id: String,
    /// 局部坐标。
    pub position: [f32; 3],
    /// 原顶点容差。
    pub tolerance: f32,
}

/// 直线支撑及其裁剪参数；不能把端点或支撑曲线相互替代。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectBodyEdge {
    /// 稳定 ID。
    pub id: String,
    /// 起点稳定 ID。
    pub start_vertex: String,
    /// 终点稳定 ID。
    pub end_vertex: String,
    /// 唯一几何权威；圆弧引用共享支撑，不保存占位Line。
    pub geometry: DirectBodyEdgeGeometry,
    /// 原生参数范围。
    pub parameter_range: [f32; 2],
    /// 原退化标志；首片正常成面与拉伸不会生成退化边。
    pub degenerate: bool,
}

/// 边在一个边界环中的有向使用。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyEdgeUse {
    /// 引用的稳定边。
    pub edge_id: String,
    /// 是否逆向使用边。
    pub reversed: bool,
}

/// 外环或孔环。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyLoop {
    /// 稳定 ID。
    pub id: String,
    /// 是否为外环。
    pub is_outer: bool,
    /// 按环方向排列的边使用。
    pub edges: Vec<DirectBodyEdgeUse>,
}

/// 一个带孔平面面。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectBodyFace {
    /// 稳定 ID。
    pub id: String,
    /// 唯一曲面支撑，非平面调用方必须显式拒绝不支持的操作。
    pub surface: DirectBodyFaceSurface,
    /// 外边界环稳定 ID。
    pub outer_loop: String,
    /// 孔环稳定 ID。
    pub inner_loops: Vec<String>,
    /// 面法向是否与 U×V 相反。
    pub reversed: bool,
}

/// 原生壳体。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyShell {
    /// 稳定 ID。
    pub id: String,
    /// 成员面稳定 ID。
    pub faces: Vec<String>,
    /// 是否声明闭合。
    pub closed: bool,
}

/// 原生实体及空腔归属。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodySolid {
    /// 稳定 ID。
    pub id: String,
    /// 外壳稳定 ID。
    pub outer_shell: String,
    /// 内壳稳定 ID。
    pub inner_shells: Vec<String>,
}

/// 原 Line 参数曲线，不以三角化或猜测 UV 重建替代原参数域。
#[derive(Debug, Clone, PartialEq)]
pub struct DirectBodyPCurve {
    /// 所属面稳定 ID。
    pub face_id: String,
    /// 所属环稳定 ID。
    pub loop_id: String,
    /// 环内边的出现序号。
    pub edge_index: usize,
    /// 对应边稳定 ID。
    pub edge_id: String,
    /// 原生参数映射；Plane解析投影委托原公共Owner。
    pub geometry: DirectBodyPCurveGeometry,
    /// 原生参数范围。
    pub parameter_range: [f32; 2],
}
