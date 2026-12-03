use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 面-面求交结果
#[derive(Debug, Clone)]
pub struct FaceIntersection<T: FloatScalar> {
    /// 交线（可能有多条）
    pub curves: Vec<IntersectionCurve<T>>,
    /// 孤立交点
    pub points: Vec<XYZ<T>>,
}

/// 交线类型
#[derive(Debug, Clone)]
pub enum IntersectionCurve<T: FloatScalar> {
    /// 无限直线；没有裁剪边界，不得伪装成任意有限线段。
    Line(rcmg_geometry::primitives::Line3<T>),
    /// 线段
    LineSegment {
        /// 起点
        start: XYZ<T>,
        /// 终点
        end: XYZ<T>,
    },
    /// 折线（采样点序列）
    Polyline(Vec<XYZ<T>>),
}

impl<T: FloatScalar> FaceIntersection<T> {
    /// 创建空的求交结果
    pub fn empty() -> Self {
        Self {
            curves: Vec::new(),
            points: Vec::new(),
        }
    }

    /// 是否为空（无交线和交点）
    pub fn is_empty(&self) -> bool {
        self.curves.is_empty() && self.points.is_empty()
    }
}
