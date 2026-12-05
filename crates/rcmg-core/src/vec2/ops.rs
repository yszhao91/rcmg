//! 原二维向量算术运算符正文。
use super::*;

// 运算符重载：Vec2 + Vec2 → Vec2
impl<T: Scalar> Add for Vec2<T> {
    type Output = Self;

    #[inline(always)]
    fn add(self, other: Self) -> Self {
        Self {
            inner: self.inner + other.inner,
        }
    }
}

impl<T: Scalar> AddAssign for Vec2<T> {
    #[inline]
    fn add_assign(&mut self, other: Self) {
        self.inner += other.inner;
    }
}

// 运算符重载：Vec2 - Vec2 → Vec2
impl<T: Scalar> Sub for Vec2<T> {
    type Output = Self;

    #[inline(always)]
    fn sub(self, other: Self) -> Self {
        Self {
            inner: self.inner - other.inner,
        }
    }
}

impl<T: Scalar> SubAssign for Vec2<T> {
    #[inline]
    fn sub_assign(&mut self, other: Self) {
        self.inner -= other.inner;
    }
}

// 运算符重载：Vec2 * Scalar → Vec2
impl<T: Scalar> Mul<T> for Vec2<T> {
    type Output = Self;

    #[inline(always)]
    fn mul(self, scalar: T) -> Self {
        Self {
            inner: self.inner * scalar,
        }
    }
}

impl<T: Scalar> MulAssign<T> for Vec2<T> {
    #[inline]
    fn mul_assign(&mut self, scalar: T) {
        self.inner *= scalar;
    }
}

// 运算符重载：Vec2 / Scalar → Vec2
impl<T: Scalar> Div<T> for Vec2<T> {
    type Output = Self;

    #[inline]
    fn div(self, scalar: T) -> Self {
        Self {
            inner: self.inner / scalar,
        }
    }
}

impl<T: Scalar> DivAssign<T> for Vec2<T> {
    #[inline]
    fn div_assign(&mut self, scalar: T) {
        self.inner /= scalar;
    }
}

// 运算符重载：-Vec2 → Vec2
impl<T: SignedScalar + Neg<Output = T>> Neg for Vec2<T> {
    type Output = Self;

    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.inner.x, -self.inner.y)
    }
}
