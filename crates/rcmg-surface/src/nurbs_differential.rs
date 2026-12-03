//! NURBS局部支撑的共同位置/有理一二阶微分；位置不依赖法向存在。
mod basis;
mod evaluation;
mod types;
mod validation;
use crate::NurbsSurface;
pub(crate) use evaluation::point as evaluate_position;
use rcmg_core::XYZ;
pub use types::{NurbsSurfaceDifferentialError, NurbsSurfaceJet};
pub(crate) use validation::validate;

/// 经完整作者数据验证的NURBS位置，不要求参数标架或法向非退化。
pub fn evaluate_nurbs_surface_point(
    surface: &NurbsSurface,
    u: f32,
    v: f32,
) -> Result<XYZ<f32>, NurbsSurfaceDifferentialError> {
    validate(surface, u, v)?;
    evaluation::point(surface, u, v)
}
/// 解析有理一/二阶微分，位置与NurbsSurface::evaluate消费同一局部累加核。
/// 支持有限正权重；整体正缩放不改变结果。零、负、消除型权重明确拒绝。
/// 返回f32；任何非零分量下溢为零或溢出均返回NonFiniteData，不静默丢失微分。
pub fn evaluate_nurbs_surface_jet(
    surface: &NurbsSurface,
    u: f32,
    v: f32,
) -> Result<NurbsSurfaceJet, NurbsSurfaceDifferentialError> {
    evaluation::narrow_jet(evaluate_wide_jet(surface, u, v)?)
}

/// 保留同一解析核的宽精度结果，供曲率等参数单位不变的内部分析消费。
pub(crate) fn evaluate_wide_jet(
    surface: &NurbsSurface,
    u: f32,
    v: f32,
) -> Result<NurbsSurfaceJet<f64>, NurbsSurfaceDifferentialError> {
    validate(surface, u, v)?;
    evaluation::jet(surface, u, v)
}

/// 法向只窄化自己的输出，不受无关二阶导数的f32表示范围限制。
pub(crate) fn evaluate_normal(
    surface: &NurbsSurface,
    u: f32,
    v: f32,
) -> Result<XYZ<f32>, NurbsSurfaceDifferentialError> {
    evaluation::encode(evaluate_wide_jet(surface, u, v)?.normal)
}
