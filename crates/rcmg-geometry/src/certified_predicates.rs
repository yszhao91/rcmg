//! 受机器检查的二进制指数域内，快速过滤与浮点展开式组成的认证几何谓词。

use alloc::{vec, vec::Vec};
use rcmg_scalar::{Expansion64 as Expansion, expansion_determinant as determinant};

mod circumcenter;
mod collinearity;
mod constructed;
mod halfplane;
pub use circumcenter::CircumcenterError;
pub use collinearity::collinear3d_checked;
pub use constructed::ConstructedPoint2;
pub use halfplane::{HalfPlane2, HalfPlaneError, HalfPlaneIntersection};

/// 几何谓词的精确符号。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredicateSign {
    /// 精确结果小于零。
    Negative,
    /// 精确结果等于零。
    Zero,
    /// 精确结果大于零。
    Positive,
}

/// 认证谓词输入错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PredicateError {
    /// 至少一个输入坐标不是有限数。
    NonFiniteInput,
    /// 统一缩放不能保持全部输入位，或本谓词的展开式指数预算不安全。
    UnsupportedDynamicRange,
}

/// 谓词符号、近似行列式和是否进入精确路径。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CertifiedPredicate {
    /// 输入通过本谓词机器算术域门禁后，经过认证的精确符号。
    pub sign: PredicateSign,
    /// 归一化坐标下的浮点估计值。
    pub estimate: f64,
    /// 是否进入浮点展开式精确判号路径。
    pub used_exact_path: bool,
}

/// 认证二维方向谓词。
///
/// 缩放丢失非零位或展开式指数预算不足时明确返回 `UnsupportedDynamicRange`。
/// 本函数门禁覆盖全部有限 `f32` 精确转为 `f64` 的输入。
pub fn orient2d_sign(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
) -> Result<CertifiedPredicate, PredicateError> {
    Ok(orientation(normalize([a, b, c], 2)?))
}

/// 同一直线的两个有向面积估计必须使用同一缩放，才能求交叉边的长度比。
pub(super) fn paired_orientations(
    a: [f64; 2],
    b: [f64; 2],
    p: [f64; 2],
    q: [f64; 2],
) -> Result<[CertifiedPredicate; 2], PredicateError> {
    let [a, b, p, q] = normalize([a, b, p, q], 2)?;
    // 快速过滤只保证符号；交点的面积比需要精确展开后的估计，尤其是近共线边。
    Ok([exact_orientation(a, b, p), exact_orientation(a, b, q)])
}

fn orientation([a, b, c]: [[f64; 2]; 3]) -> CertifiedPredicate {
    let acx = a[0] - c[0];
    let acy = a[1] - c[1];
    let bcx = b[0] - c[0];
    let bcy = b[1] - c[1];
    let fast = acx * bcy - acy * bcx;
    let bound = (3.0 + 16.0 * f64::EPSILON)
        * f64::EPSILON
        * (acx.abs() * bcy.abs() + acy.abs() * bcx.abs());
    if fast.abs() > bound {
        return certified(fast, false);
    }
    exact_orientation(a, b, c)
}

fn exact_orientation(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> CertifiedPredicate {
    let matrix = vec![
        vec![
            Expansion::difference(a[0], c[0]),
            Expansion::difference(a[1], c[1]),
        ],
        vec![
            Expansion::difference(b[0], c[0]),
            Expansion::difference(b[1], c[1]),
        ],
    ];
    exact(determinant(&matrix))
}

/// 认证三维方向谓词。
///
/// 缩放丢失非零位或展开式指数预算不足时明确返回 `UnsupportedDynamicRange`。
/// 本函数门禁覆盖全部有限 `f32` 精确转为 `f64` 的输入。
pub fn orient3d_sign(
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    d: [f64; 3],
) -> Result<CertifiedPredicate, PredicateError> {
    let [a, b, c, d] = normalize([a, b, c, d], 3)?;
    let rows = [a, b, c].map(|p| {
        p.into_iter()
            .zip(d)
            .map(|(x, y)| Expansion::difference(x, y))
            .collect::<Vec<_>>()
    });
    let value = determinant(&rows.into_iter().collect::<Vec<_>>());
    Ok(exact(value))
}

/// 认证圆内谓词。正负含义以 `a,b,c` 的方向为准。
///
/// 缩放丢失非零位或展开式指数预算不足时明确返回 `UnsupportedDynamicRange`。
/// 本函数不承诺接受所有有限 `f32`/`f64`；越域调用须传播错误。
pub fn incircle_sign(
    a: [f64; 2],
    b: [f64; 2],
    c: [f64; 2],
    d: [f64; 2],
) -> Result<CertifiedPredicate, PredicateError> {
    let [a, b, c, d] = normalize([a, b, c, d], 4)?;
    let rows = [a, b, c].map(|p| lift2(p, d));
    Ok(exact(determinant(&rows.into_iter().collect::<Vec<_>>())))
}

/// 认证球内谓词。正负含义以 `a,b,c,d` 的方向为准。
///
/// 缩放丢失非零位或展开式指数预算不足时明确返回 `UnsupportedDynamicRange`。
/// 本函数不承诺接受所有有限 `f32`/`f64`；越域调用须传播错误。
pub fn insphere_sign(
    a: [f64; 3],
    b: [f64; 3],
    c: [f64; 3],
    d: [f64; 3],
    e: [f64; 3],
) -> Result<CertifiedPredicate, PredicateError> {
    let [a, b, c, d, e] = normalize([a, b, c, d, e], 5)?;
    let rows = [a, b, c, d].map(|p| lift3(p, e));
    Ok(exact(determinant(&rows.into_iter().collect::<Vec<_>>())))
}

fn lift2(point: [f64; 2], origin: [f64; 2]) -> Vec<Expansion> {
    let x = Expansion::difference(point[0], origin[0]);
    let y = Expansion::difference(point[1], origin[1]);
    vec![x.clone(), y.clone(), x.square().add(&y.square())]
}
fn lift3(point: [f64; 3], origin: [f64; 3]) -> Vec<Expansion> {
    let x = Expansion::difference(point[0], origin[0]);
    let y = Expansion::difference(point[1], origin[1]);
    let z = Expansion::difference(point[2], origin[2]);
    vec![
        x.clone(),
        y.clone(),
        z.clone(),
        x.square().add(&y.square()).add(&z.square()),
    ]
}
fn exact(value: Expansion) -> CertifiedPredicate {
    let sign = match value.sign() {
        value if value < 0 => PredicateSign::Negative,
        0 => PredicateSign::Zero,
        _ => PredicateSign::Positive,
    };
    CertifiedPredicate {
        sign,
        estimate: value.estimate(),
        used_exact_path: true,
    }
}
fn certified(value: f64, used_exact_path: bool) -> CertifiedPredicate {
    CertifiedPredicate {
        sign: if value < 0.0 {
            PredicateSign::Negative
        } else if value > 0.0 {
            PredicateSign::Positive
        } else {
            PredicateSign::Zero
        },
        estimate: value,
        used_exact_path,
    }
}
/// 合并有限性、最大幅度和最低位保守界扫描；只有边界输入再求精确最低位。
fn normalize<const P: usize, const D: usize>(
    points: [[f64; D]; P],
    degree: i32,
) -> Result<[[f64; D]; P], PredicateError> {
    normalize_with_scale(points, degree).map(|(points, _)| points)
}
// 保留同一2幂缩放资格与原比例，供舍入构造回到作者坐标，不重写另一份指数门禁。
fn normalize_with_scale<const P: usize, const D: usize>(
    points: [[f64; D]; P],
    degree: i32,
) -> Result<([[f64; D]; P], f64), PredicateError> {
    let mut maximum_bits = 0_u64;
    let mut minimum_base = i32::MAX;
    for value in points.iter().flatten() {
        let bits = value.to_bits() & 0x7fff_ffff_ffff_ffff;
        let exponent = (bits >> 52) as i32;
        if exponent == 0x7ff {
            return Err(PredicateError::NonFiniteInput);
        }
        maximum_bits = maximum_bits.max(bits);
        if bits != 0 {
            let base = if exponent == 0 {
                -1074
            } else {
                exponent - 1075
            };
            minimum_base = minimum_base.min(base);
        }
    }
    if maximum_bits == 0 {
        return Ok((points, 1.));
    }
    let maximum_exponent = (maximum_bits >> 52) as i32;
    let scale_exponent = if maximum_exponent == 0 {
        1022
    } else {
        1023 - maximum_exponent
    };
    // L=base+ctz(significand)>=base；粗界足够时无需逐坐标计数尾零。
    if (minimum_base + scale_exponent) * degree < -960 {
        let minimum_bit = points
            .iter()
            .flatten()
            .filter_map(|&value| lowest_bit_exponent(value))
            .min()
            .ok_or(PredicateError::UnsupportedDynamicRange)?;
        if (minimum_bit + scale_exponent) * degree < -960 {
            return Err(PredicateError::UnsupportedDynamicRange);
        }
    }
    // 次数门禁已保证最低位>=-480，原2幂缩放无上溢且精确，无需重复扫描结果。
    let scale = power_of_two(scale_exponent);
    Ok((points.map(|point| point.map(|value| value * scale)), scale))
}

/// 返回有限非零 binary64 最低有效二进制位的指数，包含 subnormal。
fn lowest_bit_exponent(value: f64) -> Option<i32> {
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as i32;
    if exponent == 0x7ff {
        return None;
    }
    let fraction = bits & ((1_u64 << 52) - 1);
    let (base, significand) = if exponent == 0 {
        (-1074, fraction)
    } else {
        (exponent - 1075, fraction | (1_u64 << 52))
    };
    if significand == 0 {
        None
    } else {
        Some(base + significand.trailing_zeros() as i32)
    }
}

fn power_of_two(exponent: i32) -> f64 {
    if exponent >= -1022 {
        f64::from_bits(((exponent + 1023) as u64) << 52)
    } else {
        f64::from_bits(1_u64 << ((exponent + 1074) as u32))
    }
}

impl core::fmt::Display for PredicateError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NonFiniteInput => f.write_str("几何谓词输入必须全部为有限数"),
            Self::UnsupportedDynamicRange => f.write_str("几何谓词输入超出可认证二进制指数域"),
        }
    }
}
