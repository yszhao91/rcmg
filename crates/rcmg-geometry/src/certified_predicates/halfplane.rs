//! 原线/站点对定义闭半平面；交点保原约束，不把舍入坐标当精确作者。
use super::constructed::{from_bounds, ratio};
use super::{
    ConstructedPoint2, Expansion, PredicateError, PredicateSign, normalize, normalize_with_scale,
};
use rcmg_core::XY;
use rcmg_scalar::Interval64 as I;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Support {
    LeftLine,
    NearerPoint,
}
/// 已验证的闭半平面；Negative为内、Zero为边界、Positive为外。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HalfPlane2 {
    support: [XY<f64>; 2],
    kind: Support,
}
/// 半平面准入或交点构造失败。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HalfPlaneError {
    /// 共同认证算术域未准入。
    Predicate(PredicateError),
    /// 支持点重合，不能定义方向或平分线。
    DegenerateSupport,
    /// 唯一交点无法获得有限f64包围。
    ConstructionRange,
}
/// 两个原约束的唯一交点证明；字段私有，不可伪造原来源。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HalfPlaneIntersection {
    planes: [HalfPlane2; 2],
    position: ConstructedPoint2,
}
impl HalfPlane2 {
    /// 有向a->b左侧含边界；长度m，保原端点。
    pub fn left_of_line(a: XY<f64>, b: XY<f64>) -> Result<Self, HalfPlaneError> {
        Self::new(a, b, Support::LeftLine)
    }
    /// 到a不比到b远的闭区域；直接保站点，不构造舍入中点短线。
    pub fn nearer_point(a: XY<f64>, b: XY<f64>) -> Result<Self, HalfPlaneError> {
        Self::new(a, b, Support::NearerPoint)
    }
    fn new(a: XY<f64>, b: XY<f64>, kind: Support) -> Result<Self, HalfPlaneError> {
        normalize([xy(a), xy(b)], 2).map_err(HalfPlaneError::Predicate)?;
        if a == b {
            return Err(HalfPlaneError::DegenerateSupport);
        }
        Ok(Self {
            support: [a, b],
            kind,
        })
    }
    /// 原支持点，m，方向决定所保留一侧。
    pub fn support_points_m(&self) -> [XY<f64>; 2] {
        self.support
    }
    /// 精确判侧；区间过滤不确定时展开式精化，无epsilon。
    pub fn classify(&self, q: XY<f64>) -> Result<PredicateSign, HalfPlaneError> {
        let [a, b, q] = normalize([xy(self.support[0]), xy(self.support[1]), xy(q)], 2)
            .map_err(HalfPlaneError::Predicate)?;
        let c = interval_coefficients(self.kind, a, b);
        if let Some(s) = filtered(c[0] * point(q[0]) + c[1] * point(q[1]) + c[2]) {
            return Ok(s);
        }
        let c = coefficients(self.kind, a, b);
        Ok(sign(
            c[0].mul(&Expansion::scalar(q[0]))
                .add(&c[1].mul(&Expansion::scalar(q[1])))
                .add(&c[2])
                .sign(),
        ))
    }
    /// 唯一边界交点；平行/重合返回None，不表示两材料无交。
    /// 后继判侧沿原约束证明，不能沿舍入点估计代替。
    pub fn boundary_intersection(
        &self,
        other: &Self,
    ) -> Result<Option<HalfPlaneIntersection>, HalfPlaneError> {
        let ([a, b, c, d], scale) = normalize_with_scale(
            [
                xy(self.support[0]),
                xy(self.support[1]),
                xy(other.support[0]),
                xy(other.support[1]),
            ],
            3,
        )
        .map_err(HalfPlaneError::Predicate)?;
        let [nx, ny, den] = intersection(
            coefficients(self.kind, a, b),
            coefficients(other.kind, c, d),
        );
        if den.sign() == 0 {
            return Ok(None);
        }
        let divide = |n: &Expansion| ratio(n, &den, scale).ok_or(HalfPlaneError::ConstructionRange);
        let position = from_bounds([divide(&nx)?, divide(&ny)?], true)
            .ok_or(HalfPlaneError::ConstructionRange)?;
        Ok(Some(HalfPlaneIntersection {
            planes: [*self, *other],
            position,
        }))
    }
}
impl HalfPlaneIntersection {
    /// 坐标估计与真实点的区间包围；不授予作者身份。
    pub fn construction(&self) -> ConstructedPoint2 {
        self.position
    }
    /// 用三个原约束判侧，避免连续裁剪的坐标舍入积累。
    pub fn classify_against(&self, plane: &HalfPlane2) -> Result<PredicateSign, HalfPlaneError> {
        if self.planes.contains(plane) {
            return Ok(PredicateSign::Zero);
        }
        let [a, b, c, d, e, f] = normalize(
            [
                xy(self.planes[0].support[0]),
                xy(self.planes[0].support[1]),
                xy(self.planes[1].support[0]),
                xy(self.planes[1].support[1]),
                xy(plane.support[0]),
                xy(plane.support[1]),
            ],
            4,
        )
        .map_err(HalfPlaneError::Predicate)?;
        let first = interval_coefficients(self.planes[0].kind, a, b);
        let second = interval_coefficients(self.planes[1].kind, c, d);
        let third = interval_coefficients(plane.kind, e, f);
        let denominator = first[0] * second[1] - first[1] * second[0];
        let nx = first[1] * second[2] - first[2] * second[1];
        let ny = first[2] * second[0] - first[0] * second[2];
        let value = third[0] * nx + third[1] * ny + third[2] * denominator;
        if let (Some(n), Some(d)) = (filtered(value), filtered(denominator)) {
            return Ok(if n == d {
                PredicateSign::Positive
            } else {
                PredicateSign::Negative
            });
        }
        let [nx, ny, den] = intersection(
            coefficients(self.planes[0].kind, a, b),
            coefficients(self.planes[1].kind, c, d),
        );
        let third = coefficients(plane.kind, e, f);
        Ok(sign(
            third[0]
                .mul(&nx)
                .add(&third[1].mul(&ny))
                .add(&third[2].mul(&den))
                .sign()
                * den.sign(),
        ))
    }
}
fn intersection(a: [Expansion; 3], b: [Expansion; 3]) -> [Expansion; 3] {
    [
        a[1].mul(&b[2]).sub(&a[2].mul(&b[1])),
        a[2].mul(&b[0]).sub(&a[0].mul(&b[2])),
        a[0].mul(&b[1]).sub(&a[1].mul(&b[0])),
    ]
}
fn coefficients(kind: Support, a: [f64; 2], b: [f64; 2]) -> [Expansion; 3] {
    let dx = Expansion::difference(b[0], a[0]);
    let dy = Expansion::difference(b[1], a[1]);
    match kind {
        Support::LeftLine => [
            dy.clone(),
            Expansion::scalar(0.).sub(&dx),
            dx.mul(&Expansion::scalar(a[1]))
                .sub(&dy.mul(&Expansion::scalar(a[0]))),
        ],
        Support::NearerPoint => [
            dx.mul(&Expansion::scalar(2.)),
            dy.mul(&Expansion::scalar(2.)),
            Expansion::scalar(a[0])
                .square()
                .add(&Expansion::scalar(a[1]).square())
                .sub(&Expansion::scalar(b[0]).square())
                .sub(&Expansion::scalar(b[1]).square()),
        ],
    }
}
fn interval_coefficients(kind: Support, a: [f64; 2], b: [f64; 2]) -> [I; 3] {
    let (ax, ay, bx, by) = (point(a[0]), point(a[1]), point(b[0]), point(b[1]));
    let (dx, dy) = (bx - ax, by - ay);
    match kind {
        Support::LeftLine => [dy, point(0.) - dx, dx * ay - dy * ax],
        Support::NearerPoint => [
            dx * point(2.),
            dy * point(2.),
            ax.square() + ay.square() - bx.square() - by.square(),
        ],
    }
}
fn xy(p: XY<f64>) -> [f64; 2] {
    [p.x, p.y]
}
fn point(x: f64) -> I {
    I::point(x).expect("共同门禁保证有限")
}
fn sign(v: i8) -> PredicateSign {
    if v < 0 {
        PredicateSign::Negative
    } else if v > 0 {
        PredicateSign::Positive
    } else {
        PredicateSign::Zero
    }
}
fn filtered(v: I) -> Option<PredicateSign> {
    if v.upper() < 0. {
        Some(PredicateSign::Negative)
    } else if v.lower() > 0. {
        Some(PredicateSign::Positive)
    } else {
        None
    }
}
impl core::fmt::Display for HalfPlaneError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "HalfPlane2: {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for HalfPlaneError {}
