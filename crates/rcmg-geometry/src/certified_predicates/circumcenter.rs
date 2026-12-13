//! 外心构造独占Geometry；先原区间，病态时原展开式精化，返回包围而非伪精确点。
use super::{
    ConstructedPoint2, Expansion, PredicateError,
    constructed::{bound, from_bounds},
    normalize_with_scale,
};
use crate::Triangle2;
use rcmg_scalar::Interval64 as I;

/// 无法获得外心及有限包围；不返回非有限点或伪共线成功。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CircumcenterError {
    /// 共同认证算术域未准入。
    Predicate(PredicateError),
    /// 精确有向面积为零，无唯一外心。
    Degenerate,
    /// 区间不能有限表示，或精化后除数仍含零。
    ConstructionRange,
}
impl core::fmt::Display for CircumcenterError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Circumcenter2: {self:?}")
    }
}
#[cfg(feature = "std")]
impl std::error::Error for CircumcenterError {}

impl Triangle2<f64> {
    /// 认证输入域内返回外心坐标包围；判号/构造分开，无jitter或容差删三角。
    /// 常见情景无堆分配，病态时复用Expansion64精化。内部每个固定三点任务不可抢占。
    pub fn circumcenter_checked(&self) -> Result<ConstructedPoint2, CircumcenterError> {
        let (p, scale) = normalize_with_scale(
            [
                [self.a.x(), self.a.y()],
                [self.b.x(), self.b.y()],
                [self.c.x(), self.c.y()],
            ],
            3,
        )
        .map_err(CircumcenterError::Predicate)?;
        let values = p.map(|p| p.map(point));
        let [a, b, c] = values;
        let u = [b[0] - a[0], b[1] - a[1]];
        let v = [c[0] - a[0], c[1] - a[1]];
        let den = (u[0] * v[1] - u[1] * v[0]) * point(2.);
        let ul = u[0].square() + u[1].square();
        let vl = v[0].square() + v[1].square();
        let numerator = [
            a[0] * den + ul * v[1] - vl * u[1],
            a[1] * den + u[0] * vl - v[0] * ul,
        ];
        let fast = divide(numerator, den);
        let (normalized, used_exact_path) = match fast {
            Some(value)
                if value.iter().all(|i| {
                    i.lower().is_finite()
                        && i.upper().is_finite()
                        && i.width() <= 128. * f64::EPSILON * i.midpoint().abs().max(1.)
                }) =>
            {
                (value, false)
            }
            _ => (exact(p)?, true),
        };
        let bounds = [
            normalized[0]
                .div_outward(point(scale))
                .map_err(|_| CircumcenterError::ConstructionRange)?,
            normalized[1]
                .div_outward(point(scale))
                .map_err(|_| CircumcenterError::ConstructionRange)?,
        ];
        from_bounds(bounds, used_exact_path).ok_or(CircumcenterError::ConstructionRange)
    }
}
fn point(v: f64) -> I {
    I::point(v).expect("共同门禁已保证有限数据")
}
fn divide(n: [I; 2], d: I) -> Option<[I; 2]> {
    Some([n[0].div_outward(d).ok()?, n[1].div_outward(d).ok()?])
}
fn exact([a, b, c]: [[f64; 2]; 3]) -> Result<[I; 2], CircumcenterError> {
    let u = [
        Expansion::difference(b[0], a[0]),
        Expansion::difference(b[1], a[1]),
    ];
    let v = [
        Expansion::difference(c[0], a[0]),
        Expansion::difference(c[1], a[1]),
    ];
    let d = u[0]
        .mul(&v[1])
        .sub(&u[1].mul(&v[0]))
        .mul(&Expansion::scalar(2.));
    if d.sign() == 0 {
        return Err(CircumcenterError::Degenerate);
    }
    let ul = u[0].square().add(&u[1].square());
    let vl = v[0].square().add(&v[1].square());
    let x = Expansion::scalar(a[0])
        .mul(&d)
        .add(&ul.mul(&v[1]))
        .sub(&vl.mul(&u[1]));
    let y = Expansion::scalar(a[1])
        .mul(&d)
        .add(&u[0].mul(&vl))
        .sub(&v[0].mul(&ul));
    divide([bound(&x), bound(&y)], bound(&d)).ok_or(CircumcenterError::ConstructionRange)
}
