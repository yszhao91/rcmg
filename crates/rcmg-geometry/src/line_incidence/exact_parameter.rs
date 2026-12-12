//! 原Line ratio的可缓存精确参数证书；保持原两点参数排序和0/1端点等价。
use super::{CertifiedLinePoint, LineIncidenceError};
use core::cmp::Ordering;
use rcmg_scalar::Expansion64;

/// 从原有限非零两点定义的Line唯一Point或已认证Overlap有限边界得到N/D。
/// 不能从任意Expansion/近似参数注入；整段重叠不冒充一个参数。
#[derive(Debug, Clone)]
pub struct ExactLineParameter {
    numerator: Expansion64,
    denominator: Expansion64,
}
impl ExactLineParameter {
    pub(super) fn ratio(&self) -> (&Expansion64, &Expansion64) {
        (&self.numerator, &self.denominator)
    }
    /// 精确比较两个原生局部参数（可超出`[0,1]`）；借用缓存展开，不重复求交。
    pub fn compare(&self, other: &Self) -> Ordering {
        // f32差为2^-149格点且绝对值<2^129；二阶N/D格点2^-298、界<2^259。
        // 四阶交乘差格点2^-596、界<2^519；splitter额外2^27仍远低f64上限。
        // 各乘积非零尾量也在f64正规范围内，故原Expansion64无上/下溢截断。
        ordering(
            self.numerator
                .mul(&other.denominator)
                .sub(&other.numerator.mul(&self.denominator))
                .sign()
                * self.denominator.sign()
                * other.denominator.sign(),
        )
    }
    /// 精确比较原局部首/尾端点；不能用舍入后的0/1认领端点身份。
    pub fn compare_endpoint(&self, end: bool) -> Ordering {
        let sign = if end {
            self.numerator.sub(&self.denominator).sign()
        } else {
            self.numerator.sign()
        };
        ordering(sign * self.denominator.sign())
    }
}
fn ordering(sign: i8) -> Ordering {
    sign.cmp(&0)
}

/// 认证一对原闭线段的唯一交点，保两侧局部参数的原有理式；重叠/不交明确拒绝。
pub fn exact_line_parameters_f32(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
) -> Result<[ExactLineParameter; 2], LineIncidenceError> {
    match super::certify_line_incidence_exact_f32(first, second)? {
        super::LineIncidenceExact::Point(evidence) => Ok(evidence.into_parameters()),
        _ => Err(LineIncidenceError::Uncertain),
    }
}
pub(super) fn from_hit(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    hit: CertifiedLinePoint,
) -> Result<ExactLineParameter, LineIncidenceError> {
    let (numerator, denominator) = super::parameter::ratio(first, second, hit)?;
    Ok(ExactLineParameter {
        numerator,
        denominator,
    })
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod contract_tests;
