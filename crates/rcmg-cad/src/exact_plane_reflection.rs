//! 精确 B-Rep 平面反射门面。

use crate::{ExactOrthogonalTransform, ExactOrthogonalTransformError, transform_brep_orthogonal};
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

/// 一个经过校验的三维平面反射。
#[derive(Debug, Clone, Copy)]
pub struct ExactPlaneReflection {
    transform: ExactOrthogonalTransform,
}
impl ExactPlaneReflection {
    /// 由平面原点和法向创建反射。
    pub fn new(origin: XYZ<f32>, normal: XYZ<f32>) -> Result<Self, ExactPlaneReflectionError> {
        Ok(Self {
            transform: ExactOrthogonalTransform::plane_reflection(origin, normal)?,
        })
    }
    /// 反射空间点。
    pub fn point(self, value: XYZ<f32>) -> XYZ<f32> {
        self.transform.point(value)
    }
    /// 反射极向量。
    pub fn vector(self, value: XYZ<f32>) -> XYZ<f32> {
        self.transform.vector(value)
    }
    /// 反射轴向量。
    pub fn axial_vector(self, value: XYZ<f32>) -> XYZ<f32> {
        self.transform.axial_vector(value)
    }
    /// 返回统一正交变换表示。
    pub const fn orthogonal_transform(self) -> ExactOrthogonalTransform {
        self.transform
    }
}
/// 平面反射使用统一正交变换错误合同。
pub type ExactPlaneReflectionError = ExactOrthogonalTransformError;
/// 精确反射 Provider 的可查询能力合同。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactPlaneReflectionCapabilities {
    #[doc = "变换是否保持拓扑标识符稳定。"]
    pub stable_topology_ids: bool,
    #[doc = "是否支持解析参数曲线重建。"]
    pub analytic_pcurve_rebuild: bool,
    #[doc = "是否支持 NURBS 与过程曲面。"]
    pub nurbs_and_procedural_surfaces: bool,
    #[doc = "是否支持扫掠规律反射。"]
    pub sweep_law_reflection: bool,
    #[doc = "是否支持解析偏置曲面。"]
    pub analytic_offset_surfaces: bool,
}
/// 返回当前精确反射 Provider 的真实覆盖范围。
pub const fn exact_plane_reflection_capabilities() -> ExactPlaneReflectionCapabilities {
    ExactPlaneReflectionCapabilities {
        stable_topology_ids: true,
        analytic_pcurve_rebuild: true,
        nurbs_and_procedural_surfaces: true,
        sweep_law_reflection: true,
        analytic_offset_surfaces: true,
    }
}
/// 反射完整 B-Rep，并保持拓扑 ID、邻接关系和稳定引用。
pub fn reflect_brep_exact(
    source: &BRepTopology,
    reflection: ExactPlaneReflection,
    tolerance: f32,
) -> Result<BRepTopology, ExactPlaneReflectionError> {
    transform_brep_orthogonal(source, reflection.orthogonal_transform(), tolerance)
}
