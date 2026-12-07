//! 原生f64直边关系；判号复用认证谓词，构造为f64舍入值而非精确坐标证书。
use crate::{
    PredicateError, PredicateSign, certified_predicates::paired_orientations, orient2d_sign,
};
use rcmg_core::XY;

/// 两条闭线段的关系；参数是沿原端点方向的f64舍入值，范围`[0,1]`，不是精确参数证书。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SegmentIntersection2 {
    /// 无共同点。
    Disjoint,
    /// 唯一共同点，含端点和T接触；坐标为原生f64舍入构造。
    Point {
        /// 共同点的世界坐标，单位m；是f64舍入构造而非区间证书。
        point: XY<f64>,
        /// 分别沿第一、第二闭段的无量纲原生参数。
        parameters: [f64; 2],
    },
    /// 正长度共线区间；second随first的方向排列，可能递减。
    Overlap {
        /// 两个原输入端点，沿第一段方向排列；不能用舍入参数重复求值代替。
        points: [XY<f64>; 2],
        /// 交叠区间沿第一闭段的无量纲参数，按递增排列。
        first: [f64; 2],
        /// 同一两个交叠端点沿第二闭段的参数，保留对应次序。
        second: [f64; 2],
    },
}

/// 判定有限非零闭段；精确判号，参数比复用同尺度展开估计，构造溢出明确拒绝。
/// 输入/输出位置为m。与原f32认证区间入口不同，本入口不发布真实交点包围证书。
pub fn intersect_segments_2d(
    first: [XY<f64>; 2],
    second: [XY<f64>; 2],
) -> Result<SegmentIntersection2, PredicateError> {
    use SegmentIntersection2 as Hit;
    let coords = |p: XY<f64>| [p.x, p.y];
    let [a, b] = first;
    let [c, d] = second;
    if [a, b, c, d]
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return Err(PredicateError::NonFiniteInput);
    }
    if a == b || c == d {
        return Err(PredicateError::UnsupportedDynamicRange);
    }
    // 相邻轮廓边最常见的是精确共享端点。此时只须认证另一端是否共线，
    // 不需要构造四次展开式行列式及交点面积比；不能直接跳过共线重叠。
    if let Some(point) = [a, b].into_iter().find(|p| *p == c || *p == d) {
        let other = if c == point { d } else { c };
        return if crate::orient2d_sign(coords(a), coords(b), coords(other))?.sign
            == PredicateSign::Zero
        {
            collinear(first, second)
        } else {
            endpoint_hit(first, second, point)
        };
    }
    // 成熟裁剪内核采用过滤式方向判定：明确同侧即可拒绝；
    // 只有真正需要构造交点的候选才支付同尺度精确面积比的代价。
    let side = [
        orient2d_sign(coords(a), coords(b), coords(c))?,
        orient2d_sign(coords(a), coords(b), coords(d))?,
    ];
    if side[0].sign != PredicateSign::Zero && side[0].sign == side[1].sign {
        return Ok(Hit::Disjoint);
    }
    let ab = paired_orientations(coords(a), coords(b), coords(c), coords(d))?;
    let cd = paired_orientations(coords(c), coords(d), coords(a), coords(b))?;
    let outside = |v: &[_; 2]| {
        let [x, y]: &[crate::CertifiedPredicate; 2] = v;
        x.sign != PredicateSign::Zero && x.sign == y.sign
    };
    if outside(&ab) || outside(&cd) {
        return Ok(Hit::Disjoint);
    }
    if ab.iter().chain(&cd).all(|s| s.sign == PredicateSign::Zero) {
        return collinear(first, second);
    }
    for (p, sign, line) in [
        (c, ab[0].sign, first),
        (d, ab[1].sign, first),
        (a, cd[0].sign, second),
        (b, cd[1].sign, second),
    ] {
        if sign == PredicateSign::Zero && in_bounds(line, p) {
            return endpoint_hit(first, second, p);
        }
    }
    if ab.iter().chain(&cd).any(|s| s.sign == PredicateSign::Zero) {
        return Ok(Hit::Disjoint);
    }
    let t = cd[0].estimate / (cd[0].estimate - cd[1].estimate);
    let u = ab[0].estimate / (ab[0].estimate - ab[1].estimate);
    let point = at(first, t);
    if ![t, u, point.x, point.y].into_iter().all(f64::is_finite)
        || !(0. ..=1.).contains(&t)
        || !(0. ..=1.).contains(&u)
    {
        return Err(PredicateError::UnsupportedDynamicRange);
    }
    Ok(Hit::Point {
        point,
        parameters: [t, u],
    })
}
fn endpoint_hit(
    first: [XY<f64>; 2],
    second: [XY<f64>; 2],
    point: XY<f64>,
) -> Result<SegmentIntersection2, PredicateError> {
    let parameters = [parameter(first, point), parameter(second, point)];
    if parameters
        .into_iter()
        .any(|p| !p.is_finite() || !(0. ..=1.).contains(&p))
    {
        return Err(PredicateError::UnsupportedDynamicRange);
    }
    Ok(SegmentIntersection2::Point { point, parameters })
}
fn collinear(
    first: [XY<f64>; 2],
    second: [XY<f64>; 2],
) -> Result<SegmentIntersection2, PredicateError> {
    let [a, b] = first;
    let [c, d] = second;
    let x_axis = (b.x - a.x).abs() >= (b.y - a.y).abs();
    let axis = |p: XY<f64>| if x_axis { p.x } else { p.y };
    let lo = axis(a).min(axis(b)).max(axis(c).min(axis(d)));
    let hi = axis(a).max(axis(b)).min(axis(c).max(axis(d)));
    if lo > hi {
        return Ok(SegmentIntersection2::Disjoint);
    }
    let endpoint = |value| {
        [a, b, c, d]
            .into_iter()
            .find(|p| axis(*p) == value)
            .ok_or(PredicateError::UnsupportedDynamicRange)
    };
    let mut points = [endpoint(lo)?, endpoint(hi)?];
    if lo == hi {
        return endpoint_hit(first, second, points[0]);
    }
    if axis(a) > axis(b) {
        points.reverse();
    }
    let t = points.map(|p| parameter(first, p));
    let u = points.map(|p| parameter(second, p));
    if t.into_iter()
        .chain(u)
        .any(|p| !p.is_finite() || !(0. ..=1.).contains(&p))
        || t[0] >= t[1]
        || u[0] == u[1]
    {
        // 真正不同的端点若在f64参数中合并，明确拒绝，不伪装成点接触/空集。
        return Err(PredicateError::UnsupportedDynamicRange);
    }
    Ok(SegmentIntersection2::Overlap {
        points,
        first: t,
        second: u,
    })
}
fn in_bounds([a, b]: [XY<f64>; 2], p: XY<f64>) -> bool {
    p.x >= a.x.min(b.x) && p.x <= a.x.max(b.x) && p.y >= a.y.min(b.y) && p.y <= a.y.max(b.y)
}
fn parameter([a, b]: [XY<f64>; 2], p: XY<f64>) -> f64 {
    if p == a {
        return 0.;
    }
    if p == b {
        return 1.;
    }
    if (b.x - a.x).abs() >= (b.y - a.y).abs() {
        (p.x - a.x) / (b.x - a.x)
    } else {
        (p.y - a.y) / (b.y - a.y)
    }
}
fn at([a, b]: [XY<f64>; 2], t: f64) -> XY<f64> {
    if t == 0. {
        a
    } else if t == 1. {
        b
    } else {
        a + (b - a) * t
    }
}
