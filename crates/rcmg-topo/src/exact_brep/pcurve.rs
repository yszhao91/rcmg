//! 原参数曲线数据与面边出现位置关联。

use super::{EdgeId, FaceId, LoopId};
use alloc::vec::Vec;

/// 二维参数域中的精确曲线。
#[derive(Debug, Clone, PartialEq)]
pub enum ParametricCurve2D {
    /// 使用原生参数的仿射直线 `origin + direction * t`。
    Line {
        /// 参数零点位置。
        origin: [f32; 2],
        /// 每单位参数的方向向量。
        direction: [f32; 2],
    },
    /// 以角度为原生参数的圆弧。
    CircularArc {
        /// 圆心。
        center: [f32; 2],
        /// 半径。
        radius: f32,
    },
    /// 以角度为原生参数的椭圆弧。
    EllipseArc {
        /// 椭圆中心。
        center: [f32; 2],
        /// 第一半轴向量。
        axis_u: [f32; 2],
        /// 第二半轴向量。
        axis_v: [f32; 2],
    },
    /// 有理 B 样条参数曲线。
    Nurbs {
        /// 次数。
        degree: usize,
        /// 二维控制点。
        control_points: Vec<[f32; 2]>,
        /// 控制点权重。
        weights: Vec<f32>,
        /// 非递减节点向量。
        knots: Vec<f32>,
    },
    /// 带最大弦偏差证书的参数域自适应折线。
    AdaptivePolyline {
        /// 严格单调的三维边原生参数。
        parameters: Vec<f32>,
        /// 与参数一一对应的二维点。
        points: Vec<[f32; 2]>,
        /// 构造时验证的最大二维弦偏差。
        max_deviation: f32,
    },
}

/// 一条三维拓扑边在特定面环出现位置上的参数曲线。
#[derive(Debug, Clone, PartialEq)]
pub struct BRepPCurve {
    /// 所属面。
    pub face_id: FaceId,
    /// 所属边界环。
    pub loop_id: LoopId,
    /// 在环有向边数组中的出现索引。
    pub edge_index: usize,
    /// 对应三维拓扑边。
    pub edge_id: EdgeId,
    /// 二维参数曲线。
    pub curve: ParametricCurve2D,
    /// 与三维边一致的原生参数范围。
    pub parameter_range: (f32, f32),
}
