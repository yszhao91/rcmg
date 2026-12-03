//! 原f32仿射曲线—Plane参数关系的全区间长度证书；不认证外部来源归属或拓扑身份。
//! f32系数使最高六次乘积处于f64展开式指数域内；此合同不能改成任意f64输入。
use crate::plane_frame_relation::PlaneFrameRelationError;
use rcmg_core::XYZ;
#[path = "planar_relation/prepared.rs"]
mod prepared;
pub use prepared::PreparedPlanarParameterRelationsF32;

/// 声明关联证书的输入错误；关系超出给定长度预算返回有效false。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarParameterRelationError {
    /// 系数非有限、范围退化或长度预算不合法。
    InvalidInput,
    /// 原公共严格Frame门拒绝。
    Frame(PlaneFrameRelationError),
}

/// 认证声明的native点与真实world点间的精确实数距离不超过原长度预算。
/// 这是已有声明关系的度量验证，不得用于自动聚类/猜测未声明Plane的外部点。
pub fn certify_planar_point_within_f32(
    frame: [XYZ<f32>; 3],
    uv: [f32; 2],
    point: XYZ<f32>,
    tolerance: f32,
) -> Result<bool, PlanarParameterRelationError> {
    PreparedPlanarParameterRelationsF32::new(&frame, tolerance)?.certify_point(uv, point)
}

/// 两个已声明native位置的源长度误差；复用同一精确残差核，不把UV长度当world长度。
pub fn certify_planar_parameters_within_f32(
    frame: [XYZ<f32>; 3],
    first: [f32; 2],
    second: [f32; 2],
    tolerance: f32,
) -> Result<bool, PlanarParameterRelationError> {
    PreparedPlanarParameterRelationsF32::new(&frame, tolerance)?.certify_parameters(first, second)
}

/// 认证整个原native trim上的Line/Plane pcurve表示误差。
/// 两条实数仿射曲线之差仍仿射，欧氏范数为凸函数，闭区间最大值位于端点；
/// 端点残差/平方预算全部复用Expansion64精确计算，不是有限点采样或world epsilon。
/// range可下降但不得退化；原顺序不被改写。本函数不证明原生求值的逐位相同。
pub fn certify_planar_line_within_f32(
    frame: [XYZ<f32>; 3],
    uv: [[f32; 2]; 2],
    line: [XYZ<f32>; 2],
    range: [f32; 2],
    tolerance: f32,
) -> Result<bool, PlanarParameterRelationError> {
    PreparedPlanarParameterRelationsF32::new(&frame, tolerance)?.certify_line(uv, line, range)
}

#[cfg(test)]
#[path = "planar_relation/prepared_tests.rs"]
mod prepared_tests;
#[cfg(test)]
#[path = "planar_relation/tests.rs"]
mod tests;
