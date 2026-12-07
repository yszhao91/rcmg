//! 原Copy标量的原地运算；不为AD引入隐式梯度克隆。
use super::XYZ;
use crate::scalar::Scalar;
use core::ops::{AddAssign, DivAssign, MulAssign, SubAssign};
impl<T: Scalar> AddAssign for XYZ<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.x = self.x + other.x;
        self.y = self.y + other.y;
        self.z = self.z + other.z;
    }
}

impl<T: Scalar> SubAssign for XYZ<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.x = self.x - other.x;
        self.y = self.y - other.y;
        self.z = self.z - other.z;
    }
}

impl<T: Scalar> MulAssign<T> for XYZ<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.x = self.x * scalar;
        self.y = self.y * scalar;
        self.z = self.z * scalar;
    }
}

impl<T: Scalar> DivAssign<T> for XYZ<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.x = self.x / scalar;
        self.y = self.y / scalar;
        self.z = self.z / scalar;
    }
}
