//! 标量类型抽象
//!
//! 定义了数学运算所需的标量类型 trait。

use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Sub};

/// 标量类型抽象
///
/// 所有可以作为向量/矩阵元素的类型都必须实现此 trait。
///
/// # 要求
///
/// - `Copy + Clone`：可复制
/// - `PartialEq + PartialOrd`：可比较
/// - `Default`：有默认值
/// - `Debug`：可调试打印
///
/// # 实现类型
///
/// - `f32`, `f64`（浮点数）
/// - `i8`, `i16`, `i32`, `i64`（有符号整数）
/// - `u8`, `u16`, `u32`, `u64`（无符号整数）
pub trait Scalar:
    Copy
    + Clone
    + PartialEq
    + PartialOrd
    + Default
    + Debug
    + 'static
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
{
    /// 零值
    const ZERO: Self;

    /// 单位值
    const ONE: Self;

    /// 返回零值
    #[inline]
    fn zero() -> Self {
        Self::ZERO
    }

    /// 返回单位值
    #[inline]
    fn one() -> Self {
        Self::ONE
    }

    /// 从 f32 转换（用于常量）
    fn from_f32(v: f32) -> Self;

    /// 从原生f64构造；等同对应Rust标量转换，不先经过f32，也不承诺无损窄化。
    fn from_f64(v: f64) -> Self;

    /// 绝对值
    fn abs(self) -> Self;

    /// 最小值
    fn min(self, other: Self) -> Self;

    /// 最大值
    fn max(self, other: Self) -> Self;

    /// 限制在范围内
    fn clamp(self, min: Self, max: Self) -> Self {
        self.max(min).min(max)
    }
}

/// 浮点数标量（支持超越函数）
///
/// 浮点数类型（f32, f64）需要实现此 trait。
pub trait FloatScalar:
    SignedScalar
    + rcmg_traits::FloatConstants
    + core::ops::Rem<Output = Self>
    + core::ops::Neg<Output = Self>
{
    /// 原生尾数有效位数，用于明确数值后端的精度合同。
    const MANTISSA_DIGITS: u32;
    /// 1附近相邻可表示数的间距，不是世界长度容差。
    const EPSILON: Self;

    /// 原生双曲正弦。
    fn sinh(self) -> Self;
    /// 原生双曲余弦。
    fn cosh(self) -> Self;
    /// 与原生浮点相同的欧几里得余数；舍入结果可能等于模数绝对值。
    fn rem_euclid(self, modulus: Self) -> Self {
        let remainder = self % modulus;
        if remainder < Self::ZERO {
            remainder + modulus.abs()
        } else {
            remainder
        }
    }

    /// 平方根
    fn sqrt(self) -> Self;

    /// 正弦
    fn sin(self) -> Self;

    /// 余弦
    fn cos(self) -> Self;

    /// 同时计算正弦和余弦
    fn sin_cos(self) -> (Self, Self);

    /// 正切
    fn tan(self) -> Self;

    /// 反正弦
    fn asin(self) -> Self;

    /// 反余弦
    fn acos(self) -> Self;

    /// 反正切
    fn atan(self) -> Self;

    /// 两参数反正切
    fn atan2(self, other: Self) -> Self;

    /// 向下取整
    fn floor(self) -> Self;

    /// 向上取整
    fn ceil(self) -> Self;

    /// 四舍五入
    fn round(self) -> Self;

    /// 整数幂
    fn powi(self, n: i32) -> Self;

    /// 浮点数幂
    fn powf(self, n: Self) -> Self;

    /// 自然指数
    fn exp(self) -> Self;

    /// 自然对数
    fn ln(self) -> Self;

    /// 以 2 为底的对数
    fn log2(self) -> Self;

    /// 以 10 为底的对数
    fn log10(self) -> Self;

    /// 融合乘加（a * b + c）
    fn mul_add(self, a: Self, b: Self) -> Self;
}

/// 有符号标量
///
/// 有符号类型（f32, f64, i8, i16, i32, i64）需要实现此 trait。
pub trait SignedScalar: Scalar {
    /// 取反
    fn neg(self) -> Self;

    /// 符号函数（-1, 0, 1）
    fn signum(self) -> Self;
}

mod float32;
mod float64;
mod integers;
#[cfg(test)]
mod tests;
