//! 单一 ZYX 欧拉角反解，保留原四元数和坐标类型。

use crate::mat4_checked_trs::finite;
use crate::{FloatScalar, Quat, SignedScalar, XYZ};
use core::ops::Neg;

impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Quat<T> {
    /// 转为弧度 `(roll, pitch, yaw)`，对应 `Rz(yaw) * Ry(pitch) * Rx(roll)`。
    ///
    /// 接受有限非零四元数；先按最大分量缩放，结果不依赖输入的模长，
    /// 避免模长平方溢出/下溢。零四元数或非有限输入返回 `None`。
    /// `pitch` 位于 `[-π/2, π/2]`，另两角位于 `[-π, π]`。
    /// 精确万向节锁时将自由的 `roll` 固定为零；邻域不按匿名 epsilon
    /// 提前折叠。欧拉角不唯一，不承诺角分量连续，但保留原旋转。
    ///
    /// 半角和/差分解参考 Bernardes、Viollet (2022), 式(48)：
    /// <https://doi.org/10.1371/journal.pone.0276302>。
    /// 中间角采用两个半角模长的 `atan2` 形式，避免 `acos/asin` 在
    /// ±90° 邻域因舍入到 ±1 丢失仍可表示的余弦信息。
    pub fn try_to_euler_zyx(&self) -> Option<XYZ<T>> {
        if self.to_xyzw().to_array().into_iter().any(|v| !finite(v)) {
            return None;
        }
        let maximum = self
            .x
            .abs()
            .max(self.y.abs())
            .max(self.z.abs())
            .max(self.w.abs());
        if maximum == T::ZERO {
            return None;
        }
        let x = self.x / maximum;
        let y = self.y / maximum;
        let z = self.z / maximum;
        let w = self.w / maximum;
        let sum_half = (z + x).atan2(w - y);
        let difference_half = (z - x).atan2(w + y);
        let positive = hypot(w + y, z - x);
        let negative = hypot(w - y, z + x);
        let two = T::ONE + T::ONE;
        let pitch = two * (positive - negative).atan2(positive + negative);
        let (roll, yaw) = if negative == T::ZERO {
            (T::ZERO, two * difference_half)
        } else if positive == T::ZERO {
            (T::ZERO, two * sum_half)
        } else {
            (sum_half - difference_half, sum_half + difference_half)
        };
        let pi = T::ZERO.atan2(-T::ONE);
        Some(XYZ::new(wrap(roll, pi), pitch, wrap(yaw, pi)))
    }
}

fn hypot<T: FloatScalar>(x: T, y: T) -> T {
    let maximum = x.abs().max(y.abs());
    if maximum == T::ZERO {
        return T::ZERO;
    }
    let x = x / maximum;
    let y = y / maximum;
    maximum * (x * x + y * y).sqrt()
}

fn wrap<T: FloatScalar + Neg<Output = T>>(angle: T, pi: T) -> T {
    if angle > pi {
        angle - (pi + pi)
    } else if angle < -pi {
        angle + (pi + pi)
    } else {
        angle
    }
}
