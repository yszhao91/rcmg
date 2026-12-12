//! 一次原求交的不可伪造复用证据；参数/坐标舍入共用原唯一实现。
mod projection;
use super::{
    CertifiedLinePoint, ExactLineParameter, LineIncidence, LineIncidenceError,
    certify_line_incidence_f32,
};
pub use projection::RoundedLineIntersection;

/// 精确参数和正确舍入所共用的关系；无hit/ratio注入构造器。
#[derive(Debug, Clone)]
pub enum LineIncidenceExact {
    /// 原线性集合不相交。
    Disjoint,
    /// 原线性集合正长度重叠，可能无界，不伪装成一个交点。
    Overlap(super::CertifiedLineOverlap),
    /// 原唯一Point和其缓存双参数证书。
    Point(CertifiedLineIntersection),
}
/// 原唯一Point或已认证Overlap的一个边界端点；不是将整段Overlap伪装成Point。
/// 只由本Owner认证原输入后构造，私有端点/hit/N/D始终绑定同一次关系。
#[derive(Debug, Clone)]
pub struct CertifiedLineIntersection {
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    hit: CertifiedLinePoint,
    parameters: [ExactLineParameter; 2],
}
impl CertifiedLineIntersection {
    /// 借用同次关系的原精确参数；无界域同样以原两点的0/1为基准。
    pub fn parameters(&self) -> &[ExactLineParameter; 2] {
        &self.parameters
    }
    /// 复用原ties-even实现，返回指定侧参数映射到有限range后的f32；side只能0或1。
    pub fn round_parameter(&self, side: usize, range: [f32; 2]) -> Result<f32, LineIncidenceError> {
        if range.iter().any(|v| !v.is_finite()) || side > 1 {
            return Err(LineIncidenceError::InvalidInput);
        }
        let (first, second, hit) = if side == 0 {
            (self.first, self.second, self.hit)
        } else {
            (self.second, self.first, reversed(self.hit))
        };
        super::parameter::round_with_hit(first, second, range, hit, Some(&self.parameters[side]))
    }
    /// 同一真实交点的两坐标正确舍入，不用任一侧point(round(t))重建身份。
    pub fn round_point(&self) -> Result<[f32; 2], LineIncidenceError> {
        Ok([
            self.round_parameter(0, [self.first[0][0], self.first[1][0]])?,
            self.round_parameter(0, [self.first[0][1], self.first[1][1]])?,
        ])
    }
    /// 同一真实交点的原保守坐标界；不是舍入点box，不重新求交或移动作者几何。
    pub fn point_bounds(&self) -> [rcmg_scalar::Interval64; 2] {
        self.hit.point
    }
    /// 原同次关系的双侧局部参数界；只Copy缓存，不从RN值反推或重新求交。
    pub fn parameter_bounds(&self) -> [rcmg_scalar::Interval64; 2] {
        self.hit.parameters
    }
    /// 将唯一缓存N/D移交原调用者；不克隆，不重新求交。
    pub fn into_parameters(self) -> [ExactLineParameter; 2] {
        self.parameters
    }
}
fn reversed(hit: CertifiedLinePoint) -> CertifiedLinePoint {
    CertifiedLinePoint {
        parameters: [hit.parameters[1], hit.parameters[0]],
        point: hit.point,
    }
}
/// 只调用一次原LineIncidence认证；Point或Overlap两端各构造一次双侧缓存N/D。
/// Disjoint不分配比值；Overlap端点取原f32端点，不再求交或用区间中点猜构造。
pub fn certify_line_incidence_exact_f32(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
) -> Result<LineIncidenceExact, LineIncidenceError> {
    Ok(match certify_line_incidence_f32(first, second)? {
        LineIncidence::Disjoint => LineIncidenceExact::Disjoint,
        LineIncidence::Overlap => {
            LineIncidenceExact::Overlap(super::overlap::from_certified(first, second)?)
        }
        LineIncidence::Point(hit) => LineIncidenceExact::Point(from_hit(first, second, hit)?),
    })
}

// 唯一缓存证据装配；Point与Overlap端点复用同一原ratio/舍入正文。
pub(super) fn from_hit(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    hit: CertifiedLinePoint,
) -> Result<CertifiedLineIntersection, LineIncidenceError> {
    Ok(CertifiedLineIntersection {
        first,
        second,
        hit,
        parameters: [
            super::exact_parameter::from_hit(first, second, hit)?,
            super::exact_parameter::from_hit(second, first, reversed(hit))?,
        ],
    })
}

#[cfg(test)]
mod tests;
