//! 基于统一正交内核的精确 B-Rep 刚体变换门面。

use crate::{ExactOrthogonalTransform, ExactOrthogonalTransformError, transform_brep_orthogonal};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

/// 右手刚体变换。
#[derive(Debug, Clone, Copy)]
pub struct ExactRigidTransform {
    inner: ExactOrthogonalTransform,
}
impl ExactRigidTransform {
    /// 从平移和 `[x,y,z,w]` 四元数创建刚体变换。
    pub fn new(
        translation: XYZ<f32>,
        rotation: [f32; 4],
    ) -> Result<Self, ExactRigidTransformError> {
        ExactOrthogonalTransform::from_quaternion_translation(translation, rotation)
            .map(|inner| Self { inner })
            .map_err(Into::into)
    }
    /// 单位刚体变换。
    pub const fn identity() -> Self {
        Self {
            inner: ExactOrthogonalTransform::identity(),
        }
    }
    /// 返回 `self(other(value))` 的组合变换。
    pub fn compose(self, other: Self) -> Self {
        Self {
            inner: self.inner.compose(other.inner),
        }
    }
    /// 返回逆变换。
    pub fn inverse(self) -> Self {
        Self {
            inner: self.inner.inverse(),
        }
    }
    /// 变换空间点。
    pub fn point(self, value: XYZ<f32>) -> XYZ<f32> {
        self.inner.point(value)
    }
    /// 变换向量。
    pub fn vector(self, value: XYZ<f32>) -> XYZ<f32> {
        self.inner.vector(value)
    }
    /// 返回统一正交变换表示。
    pub const fn orthogonal_transform(self) -> ExactOrthogonalTransform {
        self.inner
    }
}
/// 刚体变换构造或几何求值错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactRigidTransformError(pub ExactOrthogonalTransformError);
impl From<ExactOrthogonalTransformError> for ExactRigidTransformError {
    fn from(value: ExactOrthogonalTransformError) -> Self {
        Self(value)
    }
}
impl fmt::Display for ExactRigidTransformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "刚体变换失败: {}", self.0)
    }
}
/// 可失败的权威刚体 B-Rep 求值接口。
pub fn try_transform_brep_rigid(
    source: &BRepTopology,
    transform: ExactRigidTransform,
    tolerance: f32,
) -> Result<BRepTopology, ExactRigidTransformError> {
    transform_brep_orthogonal(source, transform.orthogonal_transform(), tolerance)
        .map_err(Into::into)
}
/// 兼容旧调用点的刚体 B-Rep 变换。新代码应使用可失败接口。
pub fn transform_brep_rigid(source: &BRepTopology, transform: ExactRigidTransform) -> BRepTopology {
    try_transform_brep_rigid(source, transform, 1.0e-6)
        .expect("精确刚体变换失败；请迁移到 try_transform_brep_rigid 处理错误")
}
