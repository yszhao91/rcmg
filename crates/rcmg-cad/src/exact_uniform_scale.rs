//! 基于统一相似变换内核的精确 B-Rep 单位缩放门面。

use crate::{ExactSimilarityTransform, ExactSimilarityTransformError, transform_brep_similarity};
use core::fmt::{Display, Formatter};
use rcmg_topo::BRepTopology;
/// 精确拓扑等比缩放失败。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactUniformScaleError {
    #[doc = "缩放因子不是有限正数。"]
    InvalidFactor,
    #[doc = "底层几何变换失败。"]
    Geometry(ExactSimilarityTransformError),
}
impl Display for ExactUniformScaleError {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidFactor => f.write_str("精确拓扑缩放比例必须是有限正数"),
            Self::Geometry(error) => write!(f, "精确拓扑缩放失败: {error}"),
        }
    }
}
/// 对完整 B-Rep 应用统一比例，拓扑 ID 保持不变。
pub fn scale_brep_uniform(
    topology: &BRepTopology,
    factor: f32,
) -> Result<BRepTopology, ExactUniformScaleError> {
    let transform = ExactSimilarityTransform::uniform_scale(factor)
        .map_err(|_| ExactUniformScaleError::InvalidFactor)?;
    transform_brep_similarity(topology, transform, 1.0e-6).map_err(ExactUniformScaleError::Geometry)
}
