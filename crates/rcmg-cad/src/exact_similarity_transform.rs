//! 统一的正比例相似变换，覆盖单位换算、刚体和反射组合。

use crate::exact_orthogonal_geometry::ExactGeometryTransform;
use crate::exact_orthogonal_transform::transform_brep_geometry;
use crate::{ExactOrthogonalTransform, ExactOrthogonalTransformError};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

/// 正比例尺度与正交仿射部分组成的三维相似变换。
#[derive(Debug, Clone, Copy)]
pub struct ExactSimilarityTransform {
    orthogonal: ExactOrthogonalTransform,
    scale: f32,
}
impl ExactSimilarityTransform {
    /// 从正交仿射部分和有限正比例创建相似变换。
    pub fn new(
        orthogonal: ExactOrthogonalTransform,
        scale: f32,
    ) -> Result<Self, ExactSimilarityTransformError> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err(ExactSimilarityTransformError::InvalidScale);
        }
        Ok(Self { orthogonal, scale })
    }
    /// 创建以世界原点为中心的统一比例变换。
    pub fn uniform_scale(scale: f32) -> Result<Self, ExactSimilarityTransformError> {
        Self::new(ExactOrthogonalTransform::identity(), scale)
    }
    /// 从平移、四元数和统一比例创建相似变换。
    pub fn from_quaternion_translation(
        translation: XYZ<f32>,
        rotation: [f32; 4],
        scale: f32,
    ) -> Result<Self, ExactSimilarityTransformError> {
        Self::new(
            ExactOrthogonalTransform::from_quaternion_translation(translation, rotation)?,
            scale,
        )
    }
    /// 单位相似变换。
    pub const fn identity() -> Self {
        Self {
            orthogonal: ExactOrthogonalTransform::identity(),
            scale: 1.0,
        }
    }
    /// 返回 `self(before(value))` 的组合变换。
    pub fn compose(self, before: Self) -> Self {
        let composed = self.orthogonal.compose(before.orthogonal);
        let translation = self.orthogonal.vector(before.orthogonal.translation()) * self.scale
            + self.orthogonal.translation();
        Self {
            orthogonal: ExactOrthogonalTransform::from_validated_parts(
                composed.matrix(),
                translation,
                composed.determinant(),
            ),
            scale: self.scale * before.scale,
        }
    }
    /// 返回逆相似变换。
    pub fn inverse(self) -> Self {
        let inverse = self.orthogonal.inverse();
        let scale = 1.0 / self.scale;
        let translation = inverse.vector(self.orthogonal.translation()) * (-scale);
        Self {
            orthogonal: ExactOrthogonalTransform::from_validated_parts(
                inverse.matrix(),
                translation,
                inverse.determinant(),
            ),
            scale,
        }
    }
    /// 变换空间点。
    pub fn point(self, value: XYZ<f32>) -> XYZ<f32> {
        self.orthogonal.vector(value) * self.scale + self.orthogonal.translation()
    }
    /// 变换极向量并保留尺度。
    pub fn vector(self, value: XYZ<f32>) -> XYZ<f32> {
        self.orthogonal.vector(value) * self.scale
    }
    /// 返回统一长度比例。
    pub const fn scale(self) -> f32 {
        self.scale
    }
    /// 返回正交仿射部分。
    pub const fn orthogonal(self) -> ExactOrthogonalTransform {
        self.orthogonal
    }
    pub(crate) const fn geometry_transform(self) -> ExactGeometryTransform {
        ExactGeometryTransform::new(self.orthogonal, self.scale)
    }
}
/// 相似变换构造或精确几何求值错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactSimilarityTransformError {
    #[doc = "相似变换的比例无效。"]
    InvalidScale,
    #[doc = "底层几何变换失败。"]
    Geometry(ExactOrthogonalTransformError),
}
impl From<ExactOrthogonalTransformError> for ExactSimilarityTransformError {
    fn from(value: ExactOrthogonalTransformError) -> Self {
        Self::Geometry(value)
    }
}
impl fmt::Display for ExactSimilarityTransformError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidScale => write!(f, "相似变换比例必须是有限正数"),
            Self::Geometry(error) => write!(f, "相似变换几何求值失败: {error}"),
        }
    }
}
/// 使用统一几何内核变换完整 B-Rep。
pub fn transform_brep_similarity(
    source: &BRepTopology,
    transform: ExactSimilarityTransform,
    tolerance: f32,
) -> Result<BRepTopology, ExactSimilarityTransformError> {
    transform_brep_geometry(source, transform.geometry_transform(), tolerance).map_err(Into::into)
}
