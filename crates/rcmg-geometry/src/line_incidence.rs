//! 原f32两点定义的线性集合关系与参数包围；搜索、身份和容差焊接不属于本核。
use crate::{PredicateSign, orient2d_sign};
use rcmg_scalar::Interval64;
mod domains;
mod evidence;
pub use domains::{LineParameterDomain, certify_line_incidence_domains_f32};
mod exact_parameter;
pub use evidence::{
    CertifiedLineIntersection, LineIncidenceExact, RoundedLineIntersection,
    certify_line_incidence_exact_f32,
};
mod linear64;
mod overlap;
mod parameter;
mod point_projection;
pub use point_projection::project_point_parameter_f32;
mod spatial;
pub use exact_parameter::{ExactLineParameter, exact_line_parameters_f32};
pub use linear64::{SegmentIntersection2, intersect_segments_2d};
pub use overlap::CertifiedLineOverlap;
pub use parameter::round_line_parameter_f32;
pub use spatial::{
    CertifiedLineIntersection3D, CertifiedLineOverlap3D, LineIncidence3DExact,
    certify_line_incidence_3d_exact_f32,
};

/// 认证未取得输入或保守表示资格，不能当作不相交。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineIncidenceError {
    /// 非有限坐标或零长输入。
    InvalidInput,
    /// 谓词域、分母或区间表示不足；调用方必须明确拒绝。
    Uncertain,
}

/// 单个真实交点的参数与坐标区间；不认证任何给定f32存储点的误差。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CertifiedLinePoint {
    /// 按原输入两点顺序的局部参数包围；线段在`[0,1]`，射线/整线可超出该域。
    pub parameters: [Interval64; 2],
    /// 同一个数学交点的二维包围。
    pub point: [Interval64; 2],
}

/// 精确谓词给出的关系；重叠不伪装成离散交点。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineIncidence {
    /// 两条闭线段没有共同点。
    Disjoint,
    /// 存在正长度共线重叠。
    Overlap,
    /// 唯一共同点，含端点/T/内部交叉。
    Point(CertifiedLinePoint),
}

/// 对原有限f32端点判真实相交，再用唯一Interval64包围参数与构造。
/// 不使用长度epsilon/搜索容差，不把近而不交当相交；病态分母可明确Uncertain。
pub fn certify_line_incidence_f32(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
) -> Result<LineIncidence, LineIncidenceError> {
    let [a, b] = first;
    let [c, d] = second;
    if first
        .into_iter()
        .chain(second)
        .flatten()
        .any(|v| !v.is_finite())
        || a == b
        || c == d
    {
        return Err(LineIncidenceError::InvalidInput);
    }
    let signs = [
        sign(a, b, c)?,
        sign(a, b, d)?,
        sign(c, d, a)?,
        sign(c, d, b)?,
    ];
    if signs.iter().all(|x| *x == PredicateSign::Zero) {
        let (axis, lo, hi) = collinear_bounds(first, second);
        return Ok(if lo > hi {
            LineIncidence::Disjoint
        } else if lo < hi {
            LineIncidence::Overlap
        } else {
            let p = [a, b, c, d]
                .into_iter()
                .find(|p| p[axis] == lo)
                .ok_or(LineIncidenceError::Uncertain)?;
            endpoint(first, second, p)?
        });
    }
    if same_side(signs[0], signs[1]) || same_side(signs[2], signs[3]) {
        return Ok(LineIncidence::Disjoint);
    }
    for (p, s, line) in [
        (c, signs[0], first),
        (d, signs[1], first),
        (a, signs[2], second),
        (b, signs[3], second),
    ] {
        if s == PredicateSign::Zero {
            return if in_bounds(line, p) {
                endpoint(first, second, p)
            } else {
                Ok(LineIncidence::Disjoint)
            };
        }
    }
    let mut hit = support_hit(first, second)?;
    hit.parameters = [unit(hit.parameters[0])?, unit(hit.parameters[1])?];
    Ok(LineIncidence::Point(hit))
}

// 已验证输入及非平行关系后，有限/无界域共用唯一保守交点构造。
fn support_hit(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
) -> Result<CertifiedLinePoint, LineIncidenceError> {
    let [a, b] = first;
    let [c, d] = second;
    let ab = delta(a, b);
    let cd = delta(c, d);
    let ac = delta(a, c);
    let denominator = cross(ab, cd);
    let t = cross(ac, cd)
        .div_outward(denominator)
        .map_err(|_| LineIncidenceError::Uncertain)?;
    let u = cross(ac, ab)
        .div_outward(denominator)
        .map_err(|_| LineIncidenceError::Uncertain)?;
    let parameters = [t, u];
    let x = eval(first, t);
    let y = eval(second, u);
    let point = [intersect(x[0], y[0])?, intersect(x[1], y[1])?];
    finite(point)?;
    Ok(CertifiedLinePoint { parameters, point })
}

fn sign(a: [f32; 2], b: [f32; 2], c: [f32; 2]) -> Result<PredicateSign, LineIncidenceError> {
    orient2d_sign(a.map(f64::from), b.map(f64::from), c.map(f64::from))
        .map(|r| r.sign)
        .map_err(|_| LineIncidenceError::Uncertain)
}
fn same_side(a: PredicateSign, b: PredicateSign) -> bool {
    a != PredicateSign::Zero && a == b
}
fn in_bounds(line: [[f32; 2]; 2], p: [f32; 2]) -> bool {
    (0..2).all(|i| p[i] >= line[0][i].min(line[1][i]) && p[i] <= line[0][i].max(line[1][i]))
}
fn scalar(x: f32) -> Interval64 {
    Interval64::point(f64::from(x)).expect("已核有限f32")
}
fn delta(a: [f32; 2], b: [f32; 2]) -> [Interval64; 2] {
    core::array::from_fn(|i| scalar(b[i]) - scalar(a[i]))
}
fn cross(a: [Interval64; 2], b: [Interval64; 2]) -> Interval64 {
    a[0] * b[1] - a[1] * b[0]
}
fn eval(line: [[f32; 2]; 2], t: Interval64) -> [Interval64; 2] {
    let d = delta(line[0], line[1]);
    core::array::from_fn(|i| scalar(line[0][i]) + d[i] * t)
}
fn intersect(a: Interval64, b: Interval64) -> Result<Interval64, LineIncidenceError> {
    a.intersection(b).ok_or(LineIncidenceError::Uncertain)
}
fn unit(t: Interval64) -> Result<Interval64, LineIncidenceError> {
    finite([t])?;
    intersect(t, Interval64::new(0., 1.).expect("常量区间"))
}
fn finite<const N: usize>(values: [Interval64; N]) -> Result<(), LineIncidenceError> {
    if values
        .iter()
        .any(|v| !v.lower().is_finite() || !v.upper().is_finite())
    {
        Err(LineIncidenceError::Uncertain)
    } else {
        Ok(())
    }
}
fn parameter(line: [[f32; 2]; 2], p: [f32; 2]) -> Result<Interval64, LineIncidenceError> {
    unit(parameter_unbounded(line, p)?)
}
fn parameter_unbounded(line: [[f32; 2]; 2], p: [f32; 2]) -> Result<Interval64, LineIncidenceError> {
    if p == line[0] {
        return Ok(scalar(0.));
    }
    if p == line[1] {
        return Ok(scalar(1.));
    }
    let i = usize::from(line[0][0] == line[1][0]);
    (scalar(p[i]) - scalar(line[0][i]))
        .div_outward(scalar(line[1][i]) - scalar(line[0][i]))
        .map_err(|_| LineIncidenceError::Uncertain)
}
// 已由调用者认证共线；旧unit关系和新双端证据共用同一闭区间计算。
fn collinear_bounds(first: [[f32; 2]; 2], second: [[f32; 2]; 2]) -> (usize, f32, f32) {
    let [a, b] = first;
    let [c, d] = second;
    let axis = usize::from(a[0] == b[0]);
    (
        axis,
        a[axis].min(b[axis]).max(c[axis].min(d[axis])),
        a[axis].max(b[axis]).min(c[axis].max(d[axis])),
    )
}
fn endpoint(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    p: [f32; 2],
) -> Result<LineIncidence, LineIncidenceError> {
    Ok(LineIncidence::Point(endpoint_hit(first, second, p)?))
}
// 只供原incidence已证同时属于两闭线段的原端点；不开放任意点/ratio注入。
fn endpoint_hit(
    first: [[f32; 2]; 2],
    second: [[f32; 2]; 2],
    p: [f32; 2],
) -> Result<CertifiedLinePoint, LineIncidenceError> {
    Ok(CertifiedLinePoint {
        parameters: [parameter(first, p)?, parameter(second, p)?],
        point: p.map(scalar),
    })
}

#[cfg(test)]
mod tests;
