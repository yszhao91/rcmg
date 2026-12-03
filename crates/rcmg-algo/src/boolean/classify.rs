//! 点和面的分类算法

use rcmg_core::{FloatScalar, XYZ};
use rcmg_geometry::Plane;

/// 点相对于几何体的位置
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointLocation {
    /// 在几何体内部
    Inside,
    /// 在几何体外部
    Outside,
    /// 在几何体边界上
    OnBoundary,
}

/// 判断点相对于平面的位置
///
/// # 参数
/// - `point`: 待分类的点
/// - `plane`: 平面
/// - `tolerance`: 容差
pub fn classify_point<T: FloatScalar>(point: XYZ<T>, plane: &Plane<T>, tolerance: T) -> PointLocation {
    // 计算点到平面的有向距离
    let distance = plane.distance_to_point(point);

    if distance.abs() < tolerance {
        PointLocation::OnBoundary
    } else if distance > T::zero() {
        PointLocation::Inside
    } else {
        PointLocation::Outside
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_classify_point_on_plane() {
        let plane = Plane::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );
        let point = XYZ::new(1.0, 1.0, 0.0);

        let location = classify_point(point, &plane, 1e-6);
        assert_eq!(location, PointLocation::OnBoundary);
    }

    #[test]
    fn test_classify_point_above_plane() {
        let plane = Plane::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );
        let point = XYZ::new(0.0, 0.0, 1.0);

        let location = classify_point(point, &plane, 1e-6);
        assert_eq!(location, PointLocation::Inside);
    }

    #[test]
    fn test_classify_point_below_plane() {
        let plane = Plane::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );
        let point = XYZ::new(0.0, 0.0, -1.0);

        let location = classify_point(point, &plane, 1e-6);
        assert_eq!(location, PointLocation::Outside);
    }

    #[test]
    fn test_classify_point_within_tolerance() {
        let plane = Plane::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );
        let point = XYZ::new(0.0, 0.0, 1e-7);

        let location = classify_point(point, &plane, 1e-6);
        assert_eq!(location, PointLocation::OnBoundary);
    }

    #[test]
    fn test_classify_point_large_tolerance() {
        let plane = Plane::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );
        let point = XYZ::new(0.0, 0.0, 0.5);

        let location = classify_point(point, &plane, 1.0);
        assert_eq!(location, PointLocation::OnBoundary);
    }

    #[test]
    fn test_classify_point_zero_tolerance() {
        let plane = Plane::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        );
        let point = XYZ::new(0.0, 0.0, 0.0);

        let location = classify_point(point, &plane, 0.0);
        assert_eq!(location, PointLocation::OnBoundary);
    }

    #[test]
    fn test_classify_point_tilted_plane() {
        let plane = Plane::new(
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 1.0).normalize(),
        );
        let point = XYZ::new(1.0, 1.0, 1.0);

        let location = classify_point(point, &plane, 1e-6);
        assert_eq!(location, PointLocation::Inside);
    }

    #[test]
    fn test_point_location_clone() {
        let loc = PointLocation::Inside;
        let cloned = loc.clone();
        assert_eq!(loc, cloned);
    }

    #[test]
    fn test_point_location_debug() {
        let loc = PointLocation::OnBoundary;
        let debug_str = format!("{:?}", loc);
        assert!(debug_str.contains("OnBoundary"));
    }
}
