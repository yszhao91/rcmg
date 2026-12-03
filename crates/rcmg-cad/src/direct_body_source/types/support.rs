//! v3共享解析支撑；四个拓扑裁剪段引用同一圆，不重复圆参数。
use super::*;
use serde::{Deserialize, Serialize};

/// 一个完整圆弧支撑，不隐式离散成作者折线；原生边另存裁剪区间。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DirectBodyAnalyticCurve {
    /// 来源内唯一且不与拓扑稳定ID冲突的支撑身份。
    pub id: String,
    /// 原CircularArc中心。
    pub center: [f32; 3],
    /// 原CircularArc法线。
    pub normal: [f32; 3],
    /// 参数零角的参考方向。
    pub reference_direction: [f32; 3],
    /// 正半径，使用来源长度单位。
    pub radius: f32,
    /// 支撑角起点，单位弧度；v3首片必须为0。
    pub start_angle: f32,
    /// 支撑角终点；整圆为完整周期，边可取四段原生裁剪。
    pub end_angle: f32,
}

/// 保留原Line的支撑端点，不能用拓扑端点替换它们。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectBodyLine {
    /// 参数零处支撑点。
    pub start: [f32; 3],
    /// 参数一处支撑点。
    pub end: [f32; 3],
}
/// 一条边只拥有一类支撑；解析弧没有占位Line字段。
#[derive(Debug, Clone, PartialEq)]
pub enum DirectBodyEdgeGeometry {
    /// 旧v1/v2的真实直线支撑。
    Line(DirectBodyLine),
    /// v3解析圆弧，参数来自唯一共享支撑。
    CircularArc {
        /// 唯一解析支撑ID。
        curve_id: String,
    },
}
/// 一个面只拥有一类曲面，圆柱侧壁保原精确Arc拉伸参数域。
#[derive(Debug, Clone, PartialEq)]
pub enum DirectBodyFaceSurface {
    /// 原生Plane坐标架。
    Plane(DirectBodyPlane),
    /// v3仅支持CircularArc的CurveExtrusion；不授任意扫掠资格。
    CurveExtrusion {
        /// 本曲面的原生CircularArc支撑ID。
        curve_id: String,
        /// 归一化v参数每单位的源局部位移。
        direction: [f32; 3],
    },
}
/// 参数曲线不复制世界圆参数；平面原生解析投影走公共投影器。
#[derive(Debug, Clone, PartialEq)]
pub enum DirectBodyPCurveGeometry {
    /// 原Line UV映射，逐字段保旧wire。
    Line {
        /// 参数零处UV。
        origin: [f32; 2],
        /// 每原生参数单位的UV位移。
        direction: [f32; 2],
    },
    /// v3声明按同边原支撑/裁剪范围、同Face native Plane执行精确公共投影。
    /// 它不是采样/拟合，也不用于非平面侧壁。
    NativePlanarProjection,
}
/// 空白平面画精确圆，不构造Sketch/Feature持久作者。
pub struct PlanarCircleRequest {
    /// 原生平面坐标架。
    pub plane: DirectBodyPlane,
    /// 该架中的圆心UV；创建后只保唯一世界支撑中心。
    pub center: [f32; 2],
    /// 来源局部长度半径。
    pub radius: f32,
    /// 来源局部长度容差。
    pub tolerance: f32,
}
