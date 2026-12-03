//! 三角形数学模块
//!
//! 提供三角形相关的数学计算

use crate::Vec3;

/// 计算三角形面积
///
/// # 示例
///
/// ```
/// use rcmg_game::triangle::triangle_area;
/// use rcmg_game::Vec3;
///
/// let v0 = Vec3::new(0.0, 0.0, 0.0);
/// let v1 = Vec3::new(1.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
///
/// let area = triangle_area(v0, v1, v2);
/// assert!((area - 0.5).abs() < 1e-5);
/// ```
pub fn triangle_area(v0: Vec3, v1: Vec3, v2: Vec3) -> f32 {
    let edge1 = v1 - v0;
    let edge2 = v2 - v0;
    edge1.cross(edge2).length() * 0.5
}

/// 计算三角形法线
///
/// # 示例
///
/// ```
/// use rcmg_game::triangle::triangle_normal;
/// use rcmg_game::Vec3;
///
/// let v0 = Vec3::new(0.0, 0.0, 0.0);
/// let v1 = Vec3::new(1.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
///
/// let normal = triangle_normal(v0, v1, v2);
/// assert!((normal.z - 1.0).abs() < 1e-5);
/// ```
pub fn triangle_normal(v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
    let edge1 = v1 - v0;
    let edge2 = v2 - v0;
    edge1.cross(edge2).normalize()
}

/// 计算重心坐标
///
/// 给定点 p 在三角形 (v0, v1, v2) 内的重心坐标 (u, v, w)
/// 满足：p = u*v0 + v*v1 + w*v2，且 u + v + w = 1
///
/// # 返回
///
/// (u, v, w) - 重心坐标
///
/// # 示例
///
/// ```
/// use rcmg_game::triangle::barycentric_coordinates;
/// use rcmg_game::Vec3;
///
/// let v0 = Vec3::new(0.0, 0.0, 0.0);
/// let v1 = Vec3::new(1.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
/// let p = Vec3::new(0.25, 0.25, 0.0);
///
/// let (u, v, w) = barycentric_coordinates(p, v0, v1, v2);
/// assert!((u + v + w - 1.0).abs() < 1e-5);
/// ```
pub fn barycentric_coordinates(p: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> (f32, f32, f32) {
    let v0v1 = v1 - v0;
    let v0v2 = v2 - v0;
    let v0p = p - v0;

    let d00 = v0v1.dot(v0v1);
    let d01 = v0v1.dot(v0v2);
    let d11 = v0v2.dot(v0v2);
    let d20 = v0p.dot(v0v1);
    let d21 = v0p.dot(v0v2);

    let denom = d00 * d11 - d01 * d01;

    if denom.abs() < 1e-8 {
        // 退化三角形
        return (1.0, 0.0, 0.0);
    }

    let v = (d11 * d20 - d01 * d21) / denom;
    let w = (d00 * d21 - d01 * d20) / denom;
    let u = 1.0 - v - w;

    (u, v, w)
}

/// 判断点是否在三角形内
///
/// # 示例
///
/// ```
/// use rcmg_game::triangle::point_in_triangle;
/// use rcmg_game::Vec3;
///
/// let v0 = Vec3::new(0.0, 0.0, 0.0);
/// let v1 = Vec3::new(1.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
///
/// let p_inside = Vec3::new(0.25, 0.25, 0.0);
/// let p_outside = Vec3::new(2.0, 2.0, 0.0);
///
/// assert!(point_in_triangle(p_inside, v0, v1, v2));
/// assert!(!point_in_triangle(p_outside, v0, v1, v2));
/// ```
pub fn point_in_triangle(p: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> bool {
    let (u, v, w) = barycentric_coordinates(p, v0, v1, v2);
    u >= 0.0 && v >= 0.0 && w >= 0.0
}

/// 计算三角形外心（circumcenter）
///
/// 外心是三角形外接圆的圆心
///
/// # 示例
///
/// ```
/// use rcmg_game::triangle::triangle_circumcenter;
/// use rcmg_game::Vec3;
///
/// let v0 = Vec3::new(0.0, 0.0, 0.0);
/// let v1 = Vec3::new(1.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
///
/// let center = triangle_circumcenter(v0, v1, v2);
/// ```
pub fn triangle_circumcenter(v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
    let d = 2.0 * (v0.x * (v1.y - v2.y) + v1.x * (v2.y - v0.y) + v2.x * (v0.y - v1.y));

    if d.abs() < 1e-8 {
        // 退化三角形，返回中心点
        return (v0 + v1 + v2) / 3.0;
    }

    let v0_len_sq = v0.x * v0.x + v0.y * v0.y;
    let v1_len_sq = v1.x * v1.x + v1.y * v1.y;
    let v2_len_sq = v2.x * v2.x + v2.y * v2.y;

    let ux =
        (v0_len_sq * (v1.y - v2.y) + v1_len_sq * (v2.y - v0.y) + v2_len_sq * (v0.y - v1.y)) / d;
    let uy =
        (v0_len_sq * (v2.x - v1.x) + v1_len_sq * (v0.x - v2.x) + v2_len_sq * (v1.x - v0.x)) / d;

    Vec3::new(ux, uy, v0.z)
}

/// 计算三角形重心（centroid）
///
/// 重心是三角形三个顶点的平均位置
///
/// # 示例
///
/// ```
/// use rcmg_game::triangle::triangle_centroid;
/// use rcmg_game::Vec3;
///
/// let v0 = Vec3::new(0.0, 0.0, 0.0);
/// let v1 = Vec3::new(3.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 3.0, 0.0);
///
/// let centroid = triangle_centroid(v0, v1, v2);
/// assert!((centroid.x - 1.0).abs() < 1e-5);
/// assert!((centroid.y - 1.0).abs() < 1e-5);
/// ```
pub fn triangle_centroid(v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
    (v0 + v1 + v2) / 3.0
}

/// 计算点到三角形的最近点
///
/// # 示例
///
/// ```
/// use rcmg_game::triangle::closest_point_on_triangle;
/// use rcmg_game::Vec3;
///
/// let v0 = Vec3::new(0.0, 0.0, 0.0);
/// let v1 = Vec3::new(1.0, 0.0, 0.0);
/// let v2 = Vec3::new(0.0, 1.0, 0.0);
/// let p = Vec3::new(0.5, 0.5, 1.0);
///
/// let closest = closest_point_on_triangle(p, v0, v1, v2);
/// ```
pub fn closest_point_on_triangle(point: Vec3, v0: Vec3, v1: Vec3, v2: Vec3) -> Vec3 {
    let (u, v, w) = barycentric_coordinates(point, v0, v1, v2);

    // 如果在三角形内，投影到平面
    if u >= 0.0 && v >= 0.0 && w >= 0.0 {
        return v0 * u + v1 * v + v2 * w;
    }

    // 否则，找到最近的边或顶点
    let mut closest = v0;
    let mut min_dist = (point - v0).length_squared();

    // 检查边 v0-v1
    let edge_point = closest_point_on_segment(point, v0, v1);
    let dist = (point - edge_point).length_squared();
    if dist < min_dist {
        min_dist = dist;
        closest = edge_point;
    }

    // 检查边 v1-v2
    let edge_point = closest_point_on_segment(point, v1, v2);
    let dist = (point - edge_point).length_squared();
    if dist < min_dist {
        min_dist = dist;
        closest = edge_point;
    }

    // 检查边 v2-v0
    let edge_point = closest_point_on_segment(point, v2, v0);
    let dist = (point - edge_point).length_squared();
    if dist < min_dist {
        closest = edge_point;
    }

    closest
}

/// 计算点到线段的最近点
fn closest_point_on_segment(point: Vec3, a: Vec3, b: Vec3) -> Vec3 {
    let ab = b - a;
    let t = ((point - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0);
    a + ab * t
}

/// 计算三角形的包围球
///
/// # 返回
///
/// (中心, 半径)
pub fn triangle_bounding_sphere(v0: Vec3, v1: Vec3, v2: Vec3) -> (Vec3, f32) {
    let center = triangle_centroid(v0, v1, v2);
    let r0 = (v0 - center).length();
    let r1 = (v1 - center).length();
    let r2 = (v2 - center).length();
    let radius = r0.max(r1).max(r2);

    (center, radius)
}

/// 判断两个三角形是否相交（2D）
pub fn triangles_intersect_2d(a0: Vec3, a1: Vec3, a2: Vec3, b0: Vec3, b1: Vec3, b2: Vec3) -> bool {
    // 简化版：检查是否有顶点在另一个三角形内
    if point_in_triangle(b0, a0, a1, a2) {
        return true;
    }
    if point_in_triangle(b1, a0, a1, a2) {
        return true;
    }
    if point_in_triangle(b2, a0, a1, a2) {
        return true;
    }
    if point_in_triangle(a0, b0, b1, b2) {
        return true;
    }
    if point_in_triangle(a1, b0, b1, b2) {
        return true;
    }
    if point_in_triangle(a2, b0, b1, b2) {
        return true;
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triangle_area() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);

        let area = triangle_area(v0, v1, v2);
        assert!((area - 0.5).abs() < 1e-5);
    }

    #[test]
    fn test_triangle_normal() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);

        let normal = triangle_normal(v0, v1, v2);
        assert!((normal.z - 1.0).abs() < 1e-5);
        assert!((normal.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_barycentric_coordinates() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);

        // 测试顶点
        let (u, v, w) = barycentric_coordinates(v0, v0, v1, v2);
        assert!((u - 1.0).abs() < 1e-5);
        assert!(v.abs() < 1e-5);
        assert!(w.abs() < 1e-5);

        // 测试中心点
        let center = (v0 + v1 + v2) / 3.0;
        let (u, v, w) = barycentric_coordinates(center, v0, v1, v2);
        assert!((u + v + w - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_point_in_triangle() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);

        assert!(point_in_triangle(Vec3::new(0.25, 0.25, 0.0), v0, v1, v2));
        assert!(!point_in_triangle(Vec3::new(2.0, 2.0, 0.0), v0, v1, v2));
    }

    #[test]
    fn test_triangle_centroid() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(3.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 3.0, 0.0);

        let centroid = triangle_centroid(v0, v1, v2);
        assert!((centroid.x - 1.0).abs() < 1e-5);
        assert!((centroid.y - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_closest_point_on_triangle() {
        let v0 = Vec3::new(0.0, 0.0, 0.0);
        let v1 = Vec3::new(1.0, 0.0, 0.0);
        let v2 = Vec3::new(0.0, 1.0, 0.0);

        // 点在三角形内
        let p = Vec3::new(0.25, 0.25, 0.0);
        let closest = closest_point_on_triangle(p, v0, v1, v2);
        assert!((closest - p).length() < 1e-5);

        // 点在三角形外
        let p = Vec3::new(2.0, 0.0, 0.0);
        let closest = closest_point_on_triangle(p, v0, v1, v2);
        assert!((closest - v1).length() < 1e-5);
    }
}
