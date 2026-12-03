//! 几何类别显式读取；不为旧Plane消费者提供圆柱占位值。
use super::*;
impl DirectBodyEdge {
    /// 只有原Line才能读取Line支撑。
    pub fn line(&self) -> Option<&DirectBodyLine> {
        match &self.geometry {
            DirectBodyEdgeGeometry::Line(x) => Some(x),
            _ => None,
        }
    }
    /// 故障注入/显式Line编辑仍修改唯一原支撑。
    pub fn line_mut(&mut self) -> Option<&mut DirectBodyLine> {
        match &mut self.geometry {
            DirectBodyEdgeGeometry::Line(x) => Some(x),
            _ => None,
        }
    }
}
impl DirectBodyFace {
    /// 需要平面编辑的消费者必须处理None，不能把曲面当Plane。
    pub fn plane(&self) -> Option<&DirectBodyPlane> {
        match &self.surface {
            DirectBodyFaceSurface::Plane(x) => Some(x),
            _ => None,
        }
    }
    /// 仅显式Plane编辑及原负控使用。
    pub fn plane_mut(&mut self) -> Option<&mut DirectBodyPlane> {
        match &mut self.surface {
            DirectBodyFaceSurface::Plane(x) => Some(x),
            _ => None,
        }
    }
}
