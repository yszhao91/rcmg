//! 三维有限Line仅作获证坐标投影；关系、N/D和舍入仍为原二维LineIncidence正文。
use super::{
    CertifiedLineIntersection, ExactLineParameter, LineIncidenceError as Error, LineIncidenceExact,
};
use crate::{PredicateSign, line_support_relation::same_line_support_f32, orient3d_sign};
use rcmg_core::XYZ;
use rcmg_scalar::Interval64;

/// 三维原闭线段的真实关系；近交、显示折线和最近距离不授权共同拓扑端口。
// 延续二维Owner的内联双端证据：本结果有界且立即借用/移交，不再给每个Point/Overlap加Box分配。
// 当前目标Clippy报告Point=240B、Overlap=480B；接受固定栈上界，不将此取舍冒称性能实测。
#[allow(
    clippy::large_enum_variant,
    reason = "原精确双端证据保持内联，避免空间求交热路径新增每hit堆分配"
)]
#[derive(Debug, Clone)]
pub enum LineIncidence3DExact {
    /// 两条闭段没有共同点。
    Disjoint,
    /// 唯一真实交点与绑定双参数。
    Point(CertifiedLineIntersection3D),
    /// 正长度重叠的两个真实边界端点。
    Overlap(CertifiedLineOverlap3D),
}
/// 私有投影证据和三维原支撑始终绑定；不能注入任意参数或近似hit。
#[derive(Debug, Clone)]
pub struct CertifiedLineIntersection3D {
    projected: CertifiedLineIntersection,
    lines: [[[f32; 3]; 2]; 2],
}
impl CertifiedLineIntersection3D {
    /// 指定侧原局部参数映射到真实native range；复用原ties-even和端点位型政策。
    pub fn round_parameter(&self, side: usize, range: [f32; 2]) -> Result<f32, Error> {
        self.projected.round_parameter(side, range)
    }
    /// 同一真实交点的三坐标正确舍入，不使用任一侧point(round(t))。
    pub fn round_point(&self) -> Result<[f32; 3], Error> {
        let mut result = [0.; 3];
        for (axis, value) in result.iter_mut().enumerate() {
            *value = self.round_parameter(0, [self.lines[0][0][axis], self.lines[0][1][axis]])?;
        }
        Ok(result)
    }
    /// 同次证据的原参数界，只Copy，不求交或从舍入值反推参数。
    pub fn parameter_bounds(&self) -> [Interval64; 2] {
        self.projected.parameter_bounds()
    }
    /// 两侧共同三维点的保守界；第三维也由同一个获证参数映射并取交。
    pub fn point_bounds(&self) -> Result<[Interval64; 3], Error> {
        let parameters = self.parameter_bounds();
        let bound = |axis: usize| {
            let side = |i: usize| {
                super::parameter::mapped_bounds(
                    [self.lines[i][0][axis], self.lines[i][1][axis]],
                    parameters[i],
                )
            };
            let value = super::intersect(side(0), side(1))?;
            super::finite([value])?;
            Ok(value)
        };
        Ok([bound(0)?, bound(1)?, bound(2)?])
    }
    /// 移交原唯一缓存参数；不克隆或重算展开式。
    pub fn into_parameters(self) -> [ExactLineParameter; 2] {
        self.projected.into_parameters()
    }
}
/// 正长重叠两端沿第一源局部参数顺序；第二源可反向。
#[derive(Debug, Clone)]
pub struct CertifiedLineOverlap3D {
    ends: [CertifiedLineIntersection3D; 2],
}
impl CertifiedLineOverlap3D {
    /// 借用原双端证据，不重求交。
    pub fn ends(&self) -> &[CertifiedLineIntersection3D; 2] {
        &self.ends
    }
    /// 移交双端证据，不克隆缓存展开。
    pub fn into_ends(self) -> [CertifiedLineIntersection3D; 2] {
        self.ends
    }
}
/// 对有限非零三维f32段给出真实Point/Overlap/Disjoint。
/// 先由原orient3d排除skew；非平行方向只选原精确差积非零的坐标投影。
/// 该投影在两线的共同平面上可逆，故二维交点也是唯一三维交点。
/// 平行时先用原三维同载体核证明共线，再投非退化坐标；不靠epsilon选投影。
/// 比值构造/Overlap端点/正确舍入全部仍借原二维Owner；表示不足明确Err。
pub fn certify_line_incidence_3d_exact_f32(
    first: [[f32; 3]; 2],
    second: [[f32; 3]; 2],
) -> Result<LineIncidence3DExact, Error> {
    if first
        .iter()
        .chain(&second)
        .flatten()
        .any(|v| !v.is_finite())
        || first[0] == first[1]
        || second[0] == second[1]
    {
        return Err(Error::InvalidInput);
    }
    if orient3d_sign(
        first[0].map(f64::from),
        first[1].map(f64::from),
        second[0].map(f64::from),
        second[1].map(f64::from),
    )
    .map_err(|_| Error::Uncertain)?
    .sign
        != PredicateSign::Zero
    {
        return Ok(LineIncidence3DExact::Disjoint);
    }
    let axes = [[0, 1], [0, 2], [1, 2]];
    let project = |line: [[f32; 3]; 2], axes: [usize; 2]| line.map(|p| axes.map(|i| p[i]));
    let independent = axes
        .into_iter()
        .find(|&a| super::parameter::independent_directions(project(first, a), project(second, a)));
    let axes = match independent {
        Some(axes) => axes,
        None => {
            let xyz = |p: [f32; 3]| XYZ::new(p[0], p[1], p[2]);
            if !same_line_support_f32(first.map(xyz), second.map(xyz))
                .map_err(|_| Error::Uncertain)?
            {
                return Ok(LineIncidence3DExact::Disjoint);
            }
            axes.into_iter()
                .find(|&a| {
                    let line = project(first, a);
                    line[0] != line[1]
                })
                .ok_or(Error::Uncertain)?
        }
    };
    let wrap = |projected| CertifiedLineIntersection3D {
        projected,
        lines: [first, second],
    };
    Ok(
        match super::certify_line_incidence_exact_f32(project(first, axes), project(second, axes))?
        {
            LineIncidenceExact::Disjoint => LineIncidence3DExact::Disjoint,
            LineIncidenceExact::Point(point) => LineIncidence3DExact::Point(wrap(point)),
            LineIncidenceExact::Overlap(overlap) => {
                LineIncidence3DExact::Overlap(CertifiedLineOverlap3D {
                    ends: overlap.into_ends()?.map(wrap),
                })
            }
        },
    )
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod oracle_tests;

#[cfg(test)]
mod overlap_oracle_tests;
