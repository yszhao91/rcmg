//! 四元数归一化的检查边界；先缩放，避免长度不可表示时误拒绝有效旋转方向。
use super::Quat;
use crate::{FloatScalar, SignedScalar, reduction::norm};
use core::{cmp::Ordering, ops::Neg};
impl<T: FloatScalar + SignedScalar + Neg<Output = T>> Quat<T> {
    /// 归一化任意有限非零四元数；零、NaN或无穷返回None，不产生单位旋转假结果。
    ///
    /// 先以最大分量缩放，再复用原Core范数；即使原长度超过标量最大值或分量为
    /// 次正规数，旋转方向仍可归一化。原normalize的既有前置条件和算序保持不变。
    pub fn try_normalize(self) -> Option<Self> {
        let values = [self.x, self.y, self.z, self.w];
        let mut scale = T::ZERO;
        for x in values {
            if x.abs().partial_cmp(&(T::ONE / T::ZERO)) != Some(Ordering::Less) {
                return None;
            }
            scale = scale.max(x.abs());
        }
        if scale == T::ZERO {
            return None;
        }
        let values = values.map(|v| v / scale);
        let length = norm(values.into_iter());
        let [x, y, z, w] = values.map(|v| v / length);
        Some(Self::from_xyzw(x, y, z, w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checked_quaternion_normalization_keeps_extreme_finite_directions() {
        for scale in [f64::from_bits(1), 1e-300, 1., 1e300, f64::MAX] {
            let q = Quat::from_xyzw(scale, scale, scale, scale)
                .try_normalize()
                .unwrap();
            assert_eq!([q.x, q.y, q.z, q.w], [0.5; 4]);
        }
        for scale in [f32::from_bits(1), 1e-30, 1., 1e30, f32::MAX] {
            let q = Quat::from_xyzw(-scale, scale, -scale, scale)
                .try_normalize()
                .unwrap();
            assert_eq!([q.x, q.y, q.z, q.w], [-0.5, 0.5, -0.5, 0.5]);
        }
    }
    #[test]
    fn invalid_quaternions_have_no_normalized_rotation() {
        assert!(
            Quat::from_xyzw(0.0_f64, 0., 0., 0.)
                .try_normalize()
                .is_none()
        );
        for x in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert!(Quat::from_xyzw(x, 0., 0., 1.).try_normalize().is_none());
        }
    }
}
