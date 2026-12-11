//! 普通实数与拥有梯度存储的标量共同合同；不要求Copy、全序或梯度的具体布局。
use core::ops::{Add, Div, Mul, Neg, Sub};

/// 可在同一解析表达式中使用的标量。
///
/// `value`仅供离散分支、合法域和诊断，不可拿它替代参与微分的原值。
/// 分支/夹域/重节点处的导数由所属算法明确约定；本trait不认证可微性。
/// 常量构造不是单位转换。算术域错误仍遵循底层IEEE传播，由有界求值入口报告。
/// Clone可能复制梯度存储；热路径必须借用/批处理，不假定常数成本。
pub trait DifferentiableScalar:
    Clone
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// 从无梯度f64常量构造；f32显式按Rust转换窄化。
    fn constant(value: f64) -> Self;
    /// 提取当前实数值；不携梯度，不能静默回写到表达式中。
    fn value(&self) -> f64;
    /// 当前所携阶数是否有非零微分项；不是全局函数非常量的证明。
    /// 未声明的外部标量保守返回true，不能因此跳过合法域零宽处的求值。
    fn has_differentials(&self) -> bool {
        true
    }
    /// 稳定中点，保当前值及两输入各一半的微分，避免有限端点相加溢出。
    fn midpoint(self, other: Self) -> Self;
    /// 底层实数的有效位数；既有f64梯度类型默认53位。
    fn precision_bits() -> u32 {
        f64::MANTISSA_DIGITS
    }
    /// 正弦；自变量rad。
    fn sin(self) -> Self;
    /// 余弦；自变量rad。
    fn cos(self) -> Self;
    /// atan2(self, other)，输出rad；原点的可微性由求值入口处理。
    fn atan2(self, other: Self) -> Self;
    /// 平方根；零点/负域不伪造有限导数。
    fn sqrt(self) -> Self;
    /// 双曲正弦。
    fn sinh(self) -> Self;
    /// 双曲余弦。
    fn cosh(self) -> Self;
    /// 欧几里得余数，输出与self同量纲；只描述当前商分支，整周期接缝不认证可微。
    fn rem_euclid(self, modulus: Self) -> Self;
    /// 分段绝对值，零点取右侧分支；不是全域可微证明。
    fn abs_value(self) -> Self {
        if self.value() >= 0.0 { self } else { -self }
    }
}
