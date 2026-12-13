//! 同一认证域内的自适应圆内判号；不再为每条边构造堆分配Laplace子矩阵。
//! 过滤公式来自Shewchuk 1997及GeoRust robust1.2.0（MIT OR Apache-2.0），
//! 原文和许可见本crate THIRD_PARTY_NOTICES。后端类型不进入RCMG公共合同。
use super::{CertifiedPredicate, PredicateError, certified};

pub(super) fn evaluate(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    d: [f64; 2],
) -> Result<CertifiedPredicate, PredicateError> {
    // 调用者已执行原degree4无损2幂归一化和指数门禁；不放宽有限性/下溢准入。
    let [adx, ady] = [a[0] - d[0], a[1] - d[1]];
    let [bdx, bdy] = [b[0] - d[0], b[1] - d[1]];
    let [cdx, cdy] = [c[0] - d[0], c[1] - d[1]];
    let bdxcdy = bdx * cdy;
    let cdxbdy = cdx * bdy;
    let alift = adx * adx + ady * ady;
    let cdxady = cdx * ady;
    let adxcdy = adx * cdy;
    let blift = bdx * bdx + bdy * bdy;
    let adxbdy = adx * bdy;
    let bdxady = bdx * ady;
    let clift = cdx * cdx + cdy * cdy;
    let det = alift * (bdxcdy - cdxbdy) + blift * (cdxady - adxcdy) + clift * (adxbdy - bdxady);
    let permanent = (bdxcdy.abs() + cdxbdy.abs()) * alift
        + (cdxady.abs() + adxcdy.abs()) * blift
        + (adxbdy.abs() + bdxady.abs()) * clift;
    // 与固定robust版本同一运算次序/误差常量；不能用近零epsilon伪造共圆。
    let u = f64::EPSILON * 0.5;
    let error_bound = (10. + 96. * u) * u * permanent;
    if det > error_bound || -det > error_bound {
        return Ok(certified(det, false));
    }
    let point = |p: [f64; 2]| robust::Coord { x: p[0], y: p[1] };
    // 同一过滤未通过后才调用后端，它进入无堆分配的自适应展开路径。
    let value = robust::incircle(point(a), point(b), point(c), point(d));
    if !value.is_finite() {
        return Err(PredicateError::UnsupportedDynamicRange);
    }
    Ok(certified(value, true))
}
