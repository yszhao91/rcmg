//! 几何 Traits
//!
//! 提供几何变换和包围体的抽象接口。

/// 变换 trait
///
/// 定义几何变换操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::Transform;
///
/// fn transform_points<T, P>(transform: &T, points: &[P]) -> Vec<P>
/// where
///     T: Transform<P>,
///     P: Clone,
/// {
///     points.iter().map(|p| transform.transform(p)).collect()
/// }
/// ```
pub trait Transform<T> {
    /// 变换点
    fn transform(&self, point: &T) -> T;

    /// 变换向量
    fn transform_vector(&self, vector: &T) -> T;

    /// 变换法向量
    fn transform_normal(&self, normal: &T) -> T;
}

/// 插值 trait
///
/// 定义插值操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::Interpolate;
///
/// fn animate<T: Interpolate>(start: &T, end: &T, t: f64) -> T {
///     start.lerp(end, t)
/// }
/// ```
pub trait Interpolate: Sized {
    /// 线性插值
    ///
    /// # 参数
    /// - `other`: 目标值
    /// - `t`: 插值参数（通常在 [0, 1] 范围内）
    fn lerp(&self, other: &Self, t: f64) -> Self;

    /// 球面线性插值
    ///
    /// # 参数
    /// - `other`: 目标值
    /// - `t`: 插值参数（通常在 [0, 1] 范围内）
    fn slerp(&self, other: &Self, t: f64) -> Self;
}

/// 包围体 trait
///
/// 定义包围体的基本操作。
///
/// # 示例
///
/// ```no_run
/// use rcmg_traits::BoundingVolume;
///
/// fn is_inside<B: BoundingVolume>(bounds: &B, point: &B::Point) -> bool {
///     bounds.contains(point)
/// }
/// ```
pub trait BoundingVolume: Sized {
    /// 点类型
    type Point;

    /// 判断是否包含点
    fn contains(&self, point: &Self::Point) -> bool;

    /// 判断是否与另一个包围体相交
    fn intersects(&self, other: &Self) -> bool;

    /// 合并两个包围体
    fn merge(&self, other: &Self) -> Self;

    /// 扩展包围体以包含点
    fn expand(&self, point: &Self::Point) -> Self;
}

#[cfg(test)]
mod tests {
    use super::*;

    // 简单的 2D 点和变换实现用于测试
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Point2 {
        x: f64,
        y: f64,
    }

    #[derive(Debug, Clone, Copy)]
    struct Translation2 {
        dx: f64,
        dy: f64,
    }

    impl Transform<Point2> for Translation2 {
        fn transform(&self, point: &Point2) -> Point2 {
            Point2 {
                x: point.x + self.dx,
                y: point.y + self.dy,
            }
        }

        fn transform_vector(&self, vector: &Point2) -> Point2 {
            *vector // 平移不影响向量
        }

        fn transform_normal(&self, normal: &Point2) -> Point2 {
            *normal // 平移不影响法向量
        }
    }

    impl Interpolate for Point2 {
        fn lerp(&self, other: &Self, t: f64) -> Self {
            Point2 {
                x: self.x + (other.x - self.x) * t,
                y: self.y + (other.y - self.y) * t,
            }
        }

        fn slerp(&self, other: &Self, t: f64) -> Self {
            // 对于点，slerp 等同于 lerp
            self.lerp(other, t)
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq)]
    struct AABB2 {
        min: Point2,
        max: Point2,
    }

    impl BoundingVolume for AABB2 {
        type Point = Point2;

        fn contains(&self, point: &Self::Point) -> bool {
            point.x >= self.min.x
                && point.x <= self.max.x
                && point.y >= self.min.y
                && point.y <= self.max.y
        }

        fn intersects(&self, other: &Self) -> bool {
            self.min.x <= other.max.x
                && self.max.x >= other.min.x
                && self.min.y <= other.max.y
                && self.max.y >= other.min.y
        }

        fn merge(&self, other: &Self) -> Self {
            AABB2 {
                min: Point2 {
                    x: self.min.x.min(other.min.x),
                    y: self.min.y.min(other.min.y),
                },
                max: Point2 {
                    x: self.max.x.max(other.max.x),
                    y: self.max.y.max(other.max.y),
                },
            }
        }

        fn expand(&self, point: &Self::Point) -> Self {
            AABB2 {
                min: Point2 {
                    x: self.min.x.min(point.x),
                    y: self.min.y.min(point.y),
                },
                max: Point2 {
                    x: self.max.x.max(point.x),
                    y: self.max.y.max(point.y),
                },
            }
        }
    }

    #[test]
    fn test_transform() {
        let point = Point2 { x: 1.0, y: 2.0 };
        let translation = Translation2 { dx: 3.0, dy: 4.0 };

        let transformed = translation.transform(&point);
        assert_eq!(transformed.x, 4.0);
        assert_eq!(transformed.y, 6.0);
    }

    #[test]
    fn test_interpolate() {
        let p1 = Point2 { x: 0.0, y: 0.0 };
        let p2 = Point2 { x: 10.0, y: 10.0 };

        let mid = p1.lerp(&p2, 0.5);
        assert_eq!(mid.x, 5.0);
        assert_eq!(mid.y, 5.0);
    }

    #[test]
    fn test_bounding_volume() {
        let aabb = AABB2 {
            min: Point2 { x: 0.0, y: 0.0 },
            max: Point2 { x: 10.0, y: 10.0 },
        };

        assert!(aabb.contains(&Point2 { x: 5.0, y: 5.0 }));
        assert!(!aabb.contains(&Point2 { x: 15.0, y: 5.0 }));

        let aabb2 = AABB2 {
            min: Point2 { x: 5.0, y: 5.0 },
            max: Point2 { x: 15.0, y: 15.0 },
        };

        assert!(aabb.intersects(&aabb2));

        let merged = aabb.merge(&aabb2);
        assert_eq!(merged.min.x, 0.0);
        assert_eq!(merged.max.x, 15.0);
    }
}
