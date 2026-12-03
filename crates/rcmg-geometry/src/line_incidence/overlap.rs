//! 原正长度共线区间的双端证据；不创建拓扑身份、原子边或作者状态。
use super::{CertifiedLineIntersection, LineIncidenceError};

/// 已认证重叠的两个边界端点，按第一输入Line的局部参数严格升序。
/// 第二侧参数可递减；每端各有双方缓存N/D，调用方不能把两端合为同一个事件。
#[derive(Debug, Clone)]
pub struct CertifiedLineOverlap {
    ends: [CertifiedLineIntersection; 2],
}
impl CertifiedLineOverlap {
    /// 借用原双端证据；不重求交、重建参数或克隆展开。
    pub fn ends(&self) -> &[CertifiedLineIntersection; 2] {
        &self.ends
    }
    /// 移交两个端点及缓存参数；两侧出现须各自保留所属端点事件。
    pub fn into_ends(self) -> [CertifiedLineIntersection; 2] {
        self.ends
    }
}

// 只由原incidence的正长度Overlap分支调用；共线谓词不再执行。
pub(super) fn from_certified(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
) -> Result<CertifiedLineOverlap, LineIncidenceError> {
    let (axis, lo, hi) = super::collinear_bounds(first, second);
    if lo >= hi {
        return Err(LineIncidenceError::Uncertain);
    }
    let endpoint = |coordinate| {
        first
            .into_iter()
            .chain(second)
            .find(|point| point[axis] == coordinate)
            .ok_or(LineIncidenceError::Uncertain)
    };
    let mut points = [endpoint(lo)?, endpoint(hi)?];
    if first[0][axis] > first[1][axis] {
        points.reverse();
    }
    let certify = |point| {
        let hit = super::endpoint_hit(first, second, point)?;
        super::evidence::from_hit(first, second, hit)
    };
    Ok(CertifiedLineOverlap {
        ends: [certify(points[0])?, certify(points[1])?],
    })
}

#[cfg(test)]
mod tests;
