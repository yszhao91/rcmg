//! 原正长度共线区间的有界/无界边界证据；不创建拓扑身份或作者状态。
use super::{CertifiedLineIntersection, LineIncidenceError};

/// 已认证重叠的边界，按第一输入Line原生参数升序。缺少首/尾边界分别为负/正无界。
/// 第二侧参数可递减；有限边界各保双参数N/D，不把整段合为一个事件。
#[derive(Debug, Clone)]
pub struct CertifiedLineOverlap {
    ends: [Option<CertifiedLineIntersection>; 2],
}
impl CertifiedLineOverlap {
    /// 借用有限双端证据；无界集合明确Uncertain，调用boundaries保留无界状态。
    pub fn ends(&self) -> Result<[&CertifiedLineIntersection; 2], LineIncidenceError> {
        Ok([
            self.ends[0].as_ref().ok_or(LineIncidenceError::Uncertain)?,
            self.ends[1].as_ref().ok_or(LineIncidenceError::Uncertain)?,
        ])
    }
    /// 移交有限双端证据；无界集合明确Uncertain，不注入人工截取端点。
    pub fn into_ends(self) -> Result<[CertifiedLineIntersection; 2], LineIncidenceError> {
        let [first, last] = self.ends;
        Ok([
            first.ok_or(LineIncidenceError::Uncertain)?,
            last.ok_or(LineIncidenceError::Uncertain)?,
        ])
    }
    /// 按第一侧参数升序的边界；首None为负无界，尾None为正无界。
    /// `[None,None]`是整线，而非空交集。
    pub fn boundaries(&self) -> &[Option<CertifiedLineIntersection>; 2] {
        &self.ends
    }
    /// 移交同次关系的可选边界，不通过有限窗口截断无界集合。
    pub fn into_boundaries(self) -> [Option<CertifiedLineIntersection>; 2] {
        self.ends
    }
    pub(super) fn from_boundaries(ends: [Option<CertifiedLineIntersection>; 2]) -> Self {
        Self { ends }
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
        ends: [Some(certify(points[0])?), Some(certify(points[1])?)],
    })
}

#[cfg(test)]
mod tests;
