//! 新gesture的源精度下限与已验证Line的真实非零资格；数值核只有公共PointDistance。
use super::Error;
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{PointDistanceRelation, classify_point_distance_f32};

/// 只选择长度合同，不生成事件/旧Key/native关系证书；这些必须由调用者原Owner先验证。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::direct_body_source::line) enum LineLengthPolicy {
    /// 新用户gesture及原Metric路径保原源精度下限。
    SourceResolution,
    /// 已验证的原Line/子段保全部可表示正长度；世界存储真重合仍拒绝。
    RepresentedNonzero,
}
impl LineLengthPolicy {
    pub(in crate::direct_body_source::line) fn certify(
        self,
        pair: [XYZ<f32>; 2],
        tolerance: f32,
    ) -> Result<(), Error> {
        // 保原非法长度预算拒绝；零budget在原公共核中有合法的精确非零数值语义。
        if !tolerance.is_finite() || tolerance < 0. {
            return Err(Error::DegenerateOrUncertainLine);
        }
        let threshold = match self {
            Self::SourceResolution => tolerance,
            Self::RepresentedNonzero => 0.,
        };
        match classify_point_distance_f32(pair[0], pair[1], threshold) {
            Ok(PointDistanceRelation::Outside) => Ok(()),
            _ => Err(Error::DegenerateOrUncertainLine),
        }
    }
}

#[cfg(test)]
mod tests;
