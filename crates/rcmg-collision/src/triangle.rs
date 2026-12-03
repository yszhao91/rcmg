use rcmg_core::XYZ;

/// 三角形相交结果
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TriangleIntersection {
    /// 不相交
    None,
    /// 相交
    Intersecting,
    /// 共面相交
    Coplanar,
}

impl TriangleIntersection {
    /// 是否相交（包括共面相交）
    pub fn intersects(&self) -> bool {
        matches!(
            self,
            TriangleIntersection::Intersecting | TriangleIntersection::Coplanar
        )
    }
}

/// 检测两个三角形是否相交
///
/// 使用 Möller-Trumbore 算法的扩展版本
pub fn triangle_triangle_intersect(
    t1_v0: XYZ,
    t1_v1: XYZ,
    t1_v2: XYZ,
    t2_v0: XYZ,
    t2_v1: XYZ,
    t2_v2: XYZ,
) -> TriangleIntersection {
    let epsilon = 1e-6;

    // 计算三角形1的法向量和平面方程
    let t1_e1 = t1_v1 - t1_v0;
    let t1_e2 = t1_v2 - t1_v0;
    let t1_normal = t1_e1.cross(t1_e2);
    let t1_d = -t1_normal.dot(t1_v0);

    // 检查三角形2的顶点到三角形1平面的有向距离
    let d2_v0 = t1_normal.dot(t2_v0) + t1_d;
    let d2_v1 = t1_normal.dot(t2_v1) + t1_d;
    let d2_v2 = t1_normal.dot(t2_v2) + t1_d;

    // 如果所有顶点都在同一侧，则不相交
    if (d2_v0 > epsilon && d2_v1 > epsilon && d2_v2 > epsilon)
        || (d2_v0 < -epsilon && d2_v1 < -epsilon && d2_v2 < -epsilon)
    {
        return TriangleIntersection::None;
    }

    // 计算三角形2的法向量和平面方程
    let t2_e1 = t2_v1 - t2_v0;
    let t2_e2 = t2_v2 - t2_v0;
    let t2_normal = t2_e1.cross(t2_e2);
    let t2_d = -t2_normal.dot(t2_v0);

    // 检查三角形1的顶点到三角形2平面的有向距离
    let d1_v0 = t2_normal.dot(t1_v0) + t2_d;
    let d1_v1 = t2_normal.dot(t1_v1) + t2_d;
    let d1_v2 = t2_normal.dot(t1_v2) + t2_d;

    // 如果所有顶点都在同一侧，则不相交
    if (d1_v0 > epsilon && d1_v1 > epsilon && d1_v2 > epsilon)
        || (d1_v0 < -epsilon && d1_v1 < -epsilon && d1_v2 < -epsilon)
    {
        return TriangleIntersection::None;
    }

    // 检查是否共面
    if d2_v0.abs() < epsilon && d2_v1.abs() < epsilon && d2_v2.abs() < epsilon {
        // 共面情况，需要进行2D相交测试
        return if coplanar_triangles_intersect(t1_v0, t1_v1, t1_v2, t2_v0, t2_v1, t2_v2, t1_normal)
        {
            TriangleIntersection::Coplanar
        } else {
            TriangleIntersection::None
        };
    }

    // 计算交线方向
    let direction = t1_normal.cross(t2_normal);

    // 计算三角形1与交线的交点区间
    let (t1_min, t1_max) = compute_interval(t1_v0, t1_v1, t1_v2, d1_v0, d1_v1, d1_v2, direction);

    // 计算三角形2与交线的交点区间
    let (t2_min, t2_max) = compute_interval(t2_v0, t2_v1, t2_v2, d2_v0, d2_v1, d2_v2, direction);

    // 检查区间是否重叠
    if t1_min > t2_max || t2_min > t1_max {
        TriangleIntersection::None
    } else {
        TriangleIntersection::Intersecting
    }
}

/// 计算三角形与交线的交点区间
fn compute_interval(
    v0: XYZ,
    v1: XYZ,
    v2: XYZ,
    d0: f32,
    d1: f32,
    d2: f32,
    direction: XYZ,
) -> (f32, f32) {
    let epsilon = 1e-6;

    // 找到符号不同的边
    let mut t_values = [0.0; 2];
    let mut count = 0;

    // 检查边 v0-v1
    if (d0 > epsilon && d1 < -epsilon) || (d0 < -epsilon && d1 > epsilon) {
        let t = d0 / (d0 - d1);
        let p = v0 + (v1 - v0) * t;
        t_values[count] = direction.dot(p);
        count += 1;
    }

    // 检查边 v1-v2
    if (d1 > epsilon && d2 < -epsilon) || (d1 < -epsilon && d2 > epsilon) {
        let t = d1 / (d1 - d2);
        let p = v1 + (v2 - v1) * t;
        t_values[count] = direction.dot(p);
        count += 1;
    }

    // 检查边 v2-v0
    if count < 2 && ((d2 > epsilon && d0 < -epsilon) || (d2 < -epsilon && d0 > epsilon)) {
        let t = d2 / (d2 - d0);
        let p = v2 + (v0 - v2) * t;
        t_values[count] = direction.dot(p);
    }

    if t_values[0] < t_values[1] {
        (t_values[0], t_values[1])
    } else {
        (t_values[1], t_values[0])
    }
}

/// 检查共面三角形是否相交
fn coplanar_triangles_intersect(
    t1_v0: XYZ,
    t1_v1: XYZ,
    t1_v2: XYZ,
    t2_v0: XYZ,
    t2_v1: XYZ,
    t2_v2: XYZ,
    normal: XYZ,
) -> bool {
    // 投影到2D平面（选择法向量最大分量对应的平面）
    let abs_x = normal.x.abs();
    let abs_y = normal.y.abs();
    let abs_z = normal.z.abs();

    let (i, j) = if abs_x > abs_y && abs_x > abs_z {
        (1, 2) // 投影到 YZ 平面
    } else if abs_y > abs_z {
        (0, 2) // 投影到 XZ 平面
    } else {
        (0, 1) // 投影到 XY 平面
    };

    // 提取2D坐标
    let project = |v: XYZ| -> (f32, f32) {
        let coords = [v.x, v.y, v.z];
        (coords[i], coords[j])
    };

    let t1_p0 = project(t1_v0);
    let t1_p1 = project(t1_v1);
    let t1_p2 = project(t1_v2);

    let t2_p0 = project(t2_v0);
    let t2_p1 = project(t2_v1);
    let t2_p2 = project(t2_v2);

    // 检查三角形2的边是否与三角形1相交
    if edge_triangle_intersect_2d(t2_p0, t2_p1, t1_p0, t1_p1, t1_p2)
        || edge_triangle_intersect_2d(t2_p1, t2_p2, t1_p0, t1_p1, t1_p2)
        || edge_triangle_intersect_2d(t2_p2, t2_p0, t1_p0, t1_p1, t1_p2)
    {
        return true;
    }

    // 检查三角形1的边是否与三角形2相交
    if edge_triangle_intersect_2d(t1_p0, t1_p1, t2_p0, t2_p1, t2_p2)
        || edge_triangle_intersect_2d(t1_p1, t1_p2, t2_p0, t2_p1, t2_p2)
        || edge_triangle_intersect_2d(t1_p2, t1_p0, t2_p0, t2_p1, t2_p2)
    {
        return true;
    }

    // 检查一个三角形是否完全包含另一个
    point_in_triangle_2d(t1_p0, t2_p0, t2_p1, t2_p2)
        || point_in_triangle_2d(t2_p0, t1_p0, t1_p1, t1_p2)
}

/// 检查2D边是否与三角形相交
fn edge_triangle_intersect_2d(
    e0: (f32, f32),
    e1: (f32, f32),
    t0: (f32, f32),
    t1: (f32, f32),
    t2: (f32, f32),
) -> bool {
    segment_segment_intersect_2d(e0, e1, t0, t1)
        || segment_segment_intersect_2d(e0, e1, t1, t2)
        || segment_segment_intersect_2d(e0, e1, t2, t0)
}

/// 检查两条2D线段是否相交
fn segment_segment_intersect_2d(
    a0: (f32, f32),
    a1: (f32, f32),
    b0: (f32, f32),
    b1: (f32, f32),
) -> bool {
    let epsilon = 1e-6;

    let d1 = (a1.0 - a0.0, a1.1 - a0.1);
    let d2 = (b1.0 - b0.0, b1.1 - b0.1);

    let cross = d1.0 * d2.1 - d1.1 * d2.0;

    if cross.abs() < epsilon {
        return false; // 平行
    }

    let t1 = ((b0.0 - a0.0) * d2.1 - (b0.1 - a0.1) * d2.0) / cross;
    let t2 = ((b0.0 - a0.0) * d1.1 - (b0.1 - a0.1) * d1.0) / cross;

    (0.0..=1.0).contains(&t1) && (0.0..=1.0).contains(&t2)
}

/// 检查点是否在2D三角形内
fn point_in_triangle_2d(p: (f32, f32), t0: (f32, f32), t1: (f32, f32), t2: (f32, f32)) -> bool {
    let sign = |p1: (f32, f32), p2: (f32, f32), p3: (f32, f32)| -> f32 {
        (p1.0 - p3.0) * (p2.1 - p3.1) - (p2.0 - p3.0) * (p1.1 - p3.1)
    };

    let d1 = sign(p, t0, t1);
    let d2 = sign(p, t1, t2);
    let d3 = sign(p, t2, t0);

    let has_neg = d1 < 0.0 || d2 < 0.0 || d3 < 0.0;
    let has_pos = d1 > 0.0 || d2 > 0.0 || d3 > 0.0;

    !(has_neg && has_pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_triangle_intersect_basic() {
        // 相交的三角形
        let t1_v0 = XYZ::new(0.0, 0.0, 0.0);
        let t1_v1 = XYZ::new(1.0, 0.0, 0.0);
        let t1_v2 = XYZ::new(0.0, 1.0, 0.0);

        let t2_v0 = XYZ::new(0.5, 0.5, -0.5);
        let t2_v1 = XYZ::new(0.5, 0.5, 0.5);
        let t2_v2 = XYZ::new(0.5, -0.5, 0.0);

        let result = triangle_triangle_intersect(t1_v0, t1_v1, t1_v2, t2_v0, t2_v1, t2_v2);

        assert_eq!(result, TriangleIntersection::Intersecting);
    }

    #[test]
    fn test_triangle_no_intersect() {
        // 不相交的三角形
        let t1_v0 = XYZ::new(0.0, 0.0, 0.0);
        let t1_v1 = XYZ::new(1.0, 0.0, 0.0);
        let t1_v2 = XYZ::new(0.0, 1.0, 0.0);

        let t2_v0 = XYZ::new(2.0, 0.0, 0.0);
        let t2_v1 = XYZ::new(3.0, 0.0, 0.0);
        let t2_v2 = XYZ::new(2.0, 1.0, 0.0);

        let result = triangle_triangle_intersect(t1_v0, t1_v1, t1_v2, t2_v0, t2_v1, t2_v2);

        assert_eq!(result, TriangleIntersection::None);
    }

    #[test]
    fn test_triangle_coplanar_intersect() {
        // 共面相交的三角形
        let t1_v0 = XYZ::new(0.0, 0.0, 0.0);
        let t1_v1 = XYZ::new(2.0, 0.0, 0.0);
        let t1_v2 = XYZ::new(0.0, 2.0, 0.0);

        let t2_v0 = XYZ::new(1.0, 0.0, 0.0);
        let t2_v1 = XYZ::new(3.0, 0.0, 0.0);
        let t2_v2 = XYZ::new(1.0, 2.0, 0.0);

        let result = triangle_triangle_intersect(t1_v0, t1_v1, t1_v2, t2_v0, t2_v1, t2_v2);

        assert_eq!(result, TriangleIntersection::Coplanar);
    }

    #[test]
    fn test_triangle_coplanar_no_intersect() {
        // 共面不相交的三角形
        let t1_v0 = XYZ::new(0.0, 0.0, 0.0);
        let t1_v1 = XYZ::new(1.0, 0.0, 0.0);
        let t1_v2 = XYZ::new(0.0, 1.0, 0.0);

        let t2_v0 = XYZ::new(2.0, 0.0, 0.0);
        let t2_v1 = XYZ::new(3.0, 0.0, 0.0);
        let t2_v2 = XYZ::new(2.0, 1.0, 0.0);

        let result = triangle_triangle_intersect(t1_v0, t1_v1, t1_v2, t2_v0, t2_v1, t2_v2);

        assert_eq!(result, TriangleIntersection::None);
    }

    #[test]
    fn test_point_in_triangle() {
        let t0 = (0.0, 0.0);
        let t1 = (1.0, 0.0);
        let t2 = (0.0, 1.0);

        // 内部点
        assert!(point_in_triangle_2d((0.25, 0.25), t0, t1, t2));

        // 外部点
        assert!(!point_in_triangle_2d((1.0, 1.0), t0, t1, t2));

        // 边界点
        assert!(point_in_triangle_2d((0.5, 0.0), t0, t1, t2));
    }

    #[test]
    fn test_segment_intersect() {
        // 相交的线段
        let a0 = (0.0, 0.0);
        let a1 = (1.0, 1.0);
        let b0 = (0.0, 1.0);
        let b1 = (1.0, 0.0);

        assert!(segment_segment_intersect_2d(a0, a1, b0, b1));

        // 不相交的线段
        let c0 = (0.0, 0.0);
        let c1 = (1.0, 0.0);
        let d0 = (0.0, 1.0);
        let d1 = (1.0, 1.0);

        assert!(!segment_segment_intersect_2d(c0, c1, d0, d1));
    }
}
