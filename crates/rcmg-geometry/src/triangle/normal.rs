//! 原有限f32三角形的唯一认证退化/有向法向入口；不以世界面积阈值删除几何。
use alloc::vec;
use core::fmt;
use rcmg_core::{XYZ, reduction::norm};
use rcmg_scalar::{Expansion64, expansion_determinant};

/// 三角形法向不能取得可信有限输出的原因；与严格共线分开。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriangleNormalError {
    /// 至少一个原坐标不是有限f32。
    NonFiniteInput,
    /// 展开式估计或归一化不能保留非零分量，不冒充共线。
    NumericalRange,
}

impl fmt::Display for TriangleNormalError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::NonFiniteInput => "三角形顶点必须是有限f32",
            Self::NumericalRange => "三角形有向单位法向超出数值表示范围",
        })
    }
}

/// 返回按原顶点绕序确定的单位法向；仅严格共线/重复点返回`Ok(None)`。
///
/// 输入坐标及面积使用原模型单位，单位法向无量纲；不接收长度容差。
/// f32精确扩宽后通过原Scalar展开式差与二阶行列式保留消去项；二阶指数范围
/// 位于f64正常域内。三个分量保持同一未归一化尺度，最终复用Core缩放范数。
/// 返回f64以避免f32法向小分量下溢；需要f32平面的消费者须单独检查输出表示。
pub fn triangle_unit_normal_f32(
    vertices: [XYZ<f32>; 3],
) -> Result<Option<XYZ<f64>>, TriangleNormalError> {
    if vertices
        .iter()
        .any(|point| ![point.x, point.y, point.z].into_iter().all(f32::is_finite))
    {
        return Err(TriangleNormalError::NonFiniteInput);
    }
    let points = vertices.map(|point| [point.x, point.y, point.z].map(f64::from));
    let first: [Expansion64; 3] =
        core::array::from_fn(|axis| Expansion64::difference(points[1][axis], points[0][axis]));
    let second: [Expansion64; 3] =
        core::array::from_fn(|axis| Expansion64::difference(points[2][axis], points[0][axis]));
    let components = [(1, 2), (2, 0), (0, 1)].map(|(i, j)| {
        expansion_determinant(&[
            vec![first[i].clone(), first[j].clone()],
            vec![second[i].clone(), second[j].clone()],
        ])
    });
    if components.iter().all(|value| value.sign() == 0) {
        return Ok(None);
    }
    let raw = components.each_ref().map(Expansion64::estimate);
    if raw.iter().zip(&components).any(|(&value, exact)| {
        !value.is_finite()
            || (exact.sign() != 0
                && (value == 0. || value.is_sign_negative() != (exact.sign() < 0)))
    }) {
        return Err(TriangleNormalError::NumericalRange);
    }
    let length = norm(raw.into_iter());
    if !length.is_finite() || length <= 0. {
        return Err(TriangleNormalError::NumericalRange);
    }
    let unit = raw.map(|value| value / length);
    if unit
        .iter()
        .zip(raw)
        .any(|(&value, source)| !value.is_finite() || (source != 0. && value == 0.))
    {
        return Err(TriangleNormalError::NumericalRange);
    }
    Ok(Some(XYZ::new(unit[0], unit[1], unit[2])))
}
