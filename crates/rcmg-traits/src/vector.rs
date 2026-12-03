//! 向量 Traits
//!
//! 提供向量空间的抽象接口。

/// 向量空间 trait
///
/// 定义向量空间的基本操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::VectorSpace;
///
/// fn scale<V: VectorSpace>(v: &V, factor: V::Scalar) -> V {
///     v.mul(factor)
/// }
/// ```
pub trait VectorSpace: Sized + Clone {
    /// 标量类型
    type Scalar: Copy + PartialEq;

    /// 向量加法
    fn add(&self, other: &Self) -> Self;

    /// 向量减法
    fn sub(&self, other: &Self) -> Self;

    /// 标量乘法
    fn mul(&self, scalar: Self::Scalar) -> Self;

    /// 标量除法
    fn div(&self, scalar: Self::Scalar) -> Self;

    /// 向量取反
    fn neg(&self) -> Self;
}

/// 内积空间 trait
///
/// 定义具有内积的向量空间。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::InnerProduct;
///
/// fn squared_length<V: InnerProduct>(value: &V) -> V::Scalar {
///     value.norm_squared()
/// }
/// ```
pub trait InnerProduct: VectorSpace {
    /// 内积（点积）
    fn dot(&self, other: &Self) -> Self::Scalar;

    /// 范数的平方
    fn norm_squared(&self) -> Self::Scalar;

    /// 范数（长度）
    fn norm(&self) -> Self::Scalar;

    /// 归一化
    fn normalize(&self) -> Self;

    /// 到另一个向量的距离
    fn distance(&self, other: &Self) -> Self::Scalar {
        self.sub(other).norm()
    }

    /// 到另一个向量的距离的平方
    fn distance_squared(&self, other: &Self) -> Self::Scalar {
        self.sub(other).norm_squared()
    }
}

/// 叉积 trait
///
/// 定义三维向量的叉积操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::CrossProduct;
///
/// fn compute_normal<V: CrossProduct>(a: &V, b: &V) -> V {
///     a.cross(b)
/// }
/// ```
pub trait CrossProduct: VectorSpace {
    /// 叉积
    fn cross(&self, other: &Self) -> Self;
}

#[cfg(test)]
mod tests {
    use super::*;

    // 简单的 2D 向量实现用于测试
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Vec2 {
        x: f64,
        y: f64,
    }

    impl VectorSpace for Vec2 {
        type Scalar = f64;

        fn add(&self, other: &Self) -> Self {
            Vec2 {
                x: self.x + other.x,
                y: self.y + other.y,
            }
        }

        fn sub(&self, other: &Self) -> Self {
            Vec2 {
                x: self.x - other.x,
                y: self.y - other.y,
            }
        }

        fn mul(&self, scalar: Self::Scalar) -> Self {
            Vec2 {
                x: self.x * scalar,
                y: self.y * scalar,
            }
        }

        fn div(&self, scalar: Self::Scalar) -> Self {
            Vec2 {
                x: self.x / scalar,
                y: self.y / scalar,
            }
        }

        fn neg(&self) -> Self {
            Vec2 {
                x: -self.x,
                y: -self.y,
            }
        }
    }

    impl InnerProduct for Vec2 {
        fn dot(&self, other: &Self) -> Self::Scalar {
            self.x * other.x + self.y * other.y
        }

        fn norm_squared(&self) -> Self::Scalar {
            self.dot(self)
        }

        fn norm(&self) -> Self::Scalar {
            self.norm_squared().sqrt()
        }

        fn normalize(&self) -> Self {
            let n = self.norm();
            if n > 0.0 { self.div(n) } else { *self }
        }
    }

    #[test]
    fn test_vector_space() {
        let v1 = Vec2 { x: 1.0, y: 2.0 };
        let v2 = Vec2 { x: 3.0, y: 4.0 };

        let sum = v1.add(&v2);
        assert_eq!(sum.x, 4.0);
        assert_eq!(sum.y, 6.0);

        let diff = v1.sub(&v2);
        assert_eq!(diff.x, -2.0);
        assert_eq!(diff.y, -2.0);

        let scaled = v1.mul(2.0);
        assert_eq!(scaled.x, 2.0);
        assert_eq!(scaled.y, 4.0);

        let neg = v1.neg();
        assert_eq!(neg.x, -1.0);
        assert_eq!(neg.y, -2.0);
    }

    #[test]
    fn test_inner_product() {
        let v1 = Vec2 { x: 3.0, y: 4.0 };
        let v2 = Vec2 { x: 1.0, y: 0.0 };

        assert_eq!(v1.dot(&v2), 3.0);
        assert_eq!(v1.norm_squared(), 25.0);
        assert_eq!(v1.norm(), 5.0);

        let normalized = v1.normalize();
        assert!((normalized.norm() - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_distance() {
        let v1 = Vec2 { x: 0.0, y: 0.0 };
        let v2 = Vec2 { x: 3.0, y: 4.0 };

        assert_eq!(v1.distance(&v2), 5.0);
        assert_eq!(v1.distance_squared(&v2), 25.0);
    }
}
