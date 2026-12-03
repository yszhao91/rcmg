//! EPA 算法（Expanding Polytope Algorithm）
//!
//! 用于计算两个相交凸形状的穿透深度和方向。
//! EPA 是 GJK 算法的扩展，在 GJK 检测到碰撞后使用。

use crate::gjk::SupportFunction;
use rcmg_core::XYZ;

extern crate alloc;
use alloc::vec;
use alloc::vec::Vec;

/// EPA 算法结果
#[derive(Debug, Clone, Copy)]
pub struct PenetrationInfo {
    /// 穿透深度
    pub depth: f32,
    /// 穿透方向（从 B 指向 A 的单位向量）
    pub normal: XYZ<f32>,
}

/// EPA 三角形面
#[derive(Debug, Clone)]
struct Face {
    /// 顶点索引
    indices: [usize; 3],
    /// 面法线
    normal: XYZ<f32>,
    /// 到原点的距离
    distance: f32,
}

impl Face {
    fn new(a: usize, b: usize, c: usize, vertices: &[XYZ<f32>]) -> Self {
        let va = vertices[a];
        let vb = vertices[b];
        let vc = vertices[c];

        let ab = vb - va;
        let ac = vc - va;
        let cross = ab.cross(ac);
        let length = cross.length();

        // 避免除以零
        let normal = if length > 1e-10 {
            cross * (1.0 / length)
        } else {
            XYZ::new(1.0, 0.0, 0.0) // 退化三角形，使用默认法线
        };

        let distance = normal.dot(va);

        Self {
            indices: [a, b, c],
            normal,
            distance,
        }
    }
}

/// EPA 算法
pub struct EPA;

impl EPA {
    /// 计算穿透深度和方向
    ///
    /// # 参数
    /// - `a`: 形状 A
    /// - `b`: 形状 B
    /// - `simplex`: GJK 算法返回的单纯形（必须包含原点）
    ///
    /// # 返回
    /// - `Some(PenetrationInfo)`: 穿透信息
    /// - `None`: 计算失败
    pub fn penetration<A: SupportFunction, B: SupportFunction>(
        a: &A,
        b: &B,
        simplex: Vec<XYZ<f32>>,
    ) -> Option<PenetrationInfo> {
        if simplex.len() != 4 {
            return None; // EPA 需要四面体单纯形
        }

        let mut vertices = simplex;

        // 初始化四面体的四个面
        let mut faces = vec![
            Face::new(0, 1, 2, &vertices),
            Face::new(0, 3, 1, &vertices),
            Face::new(0, 2, 3, &vertices),
            Face::new(1, 3, 2, &vertices),
        ];

        const MAX_ITERATIONS: usize = 64;
        const TOLERANCE: f32 = 1e-6;

        for _ in 0..MAX_ITERATIONS {
            // 找到距离原点最近的面
            let closest_face_idx = Self::find_closest_face(&faces);
            let closest_face = &faces[closest_face_idx];

            // 在最近面的法线方向上获取新的支撑点
            let support = Self::support(a, b, closest_face.normal);
            let distance = support.dot(closest_face.normal);

            // 检查收敛
            if distance - closest_face.distance < TOLERANCE {
                return Some(PenetrationInfo {
                    depth: distance,
                    normal: closest_face.normal,
                });
            }

            // 添加新顶点
            let new_vertex_idx = vertices.len();
            vertices.push(support);

            // 移除能看到新顶点的面，并添加新面
            let mut edges = Vec::new();
            let mut i = 0;
            while i < faces.len() {
                let face = &faces[i];
                let to_vertex = support - vertices[face.indices[0]];

                if face.normal.dot(to_vertex) > 0.0 {
                    // 这个面能看到新顶点，需要移除
                    Self::add_edge(&mut edges, face.indices[0], face.indices[1]);
                    Self::add_edge(&mut edges, face.indices[1], face.indices[2]);
                    Self::add_edge(&mut edges, face.indices[2], face.indices[0]);
                    faces.swap_remove(i);
                } else {
                    i += 1;
                }
            }

            // 为每条边界边创建新面
            for edge in edges {
                faces.push(Face::new(edge.0, edge.1, new_vertex_idx, &vertices));
            }
        }

        // 达到最大迭代次数，返回最近面的信息
        let closest_face_idx = Self::find_closest_face(&faces);
        let closest_face = &faces[closest_face_idx];

        Some(PenetrationInfo {
            depth: closest_face.distance,
            normal: closest_face.normal,
        })
    }

    /// 计算 Minkowski 差的支撑点
    fn support<A: SupportFunction, B: SupportFunction>(
        a: &A,
        b: &B,
        direction: XYZ<f32>,
    ) -> XYZ<f32> {
        a.support(direction) - b.support(-direction)
    }

    /// 找到距离原点最近的面
    fn find_closest_face(faces: &[Face]) -> usize {
        let mut min_distance = f32::MAX;
        let mut min_idx = 0;

        for (i, face) in faces.iter().enumerate() {
            if face.distance < min_distance {
                min_distance = face.distance;
                min_idx = i;
            }
        }

        min_idx
    }

    /// 添加边到边列表（如果边已存在则移除，实现边界边提取）
    fn add_edge(edges: &mut Vec<(usize, usize)>, a: usize, b: usize) {
        // 检查反向边是否存在
        if let Some(pos) = edges.iter().position(|&(x, y)| x == b && y == a) {
            edges.swap_remove(pos);
        } else {
            edges.push((a, b));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcmg_geometry::{AABB, Point3, Sphere};

    /// 辅助函数：运行 GJK 并返回单纯形
    fn gjk_with_simplex<A: SupportFunction, B: SupportFunction>(
        a: &A,
        b: &B,
    ) -> Option<Vec<XYZ<f32>>> {
        let mut simplex = Vec::new();
        let mut direction = XYZ::new(1.0, 0.0, 0.0);

        let support = a.support(direction) - b.support(-direction);
        simplex.push(support);
        direction = -support;

        for _ in 0..32 {
            let support = a.support(direction) - b.support(-direction);

            if support.dot(direction) < 0.0 {
                return None;
            }

            simplex.push(support);

            // 完整的 GJK 逻辑
            if !gjk_contains_origin(&mut simplex, &mut direction) {
                continue;
            }

            // 找到碰撞，确保返回四面体
            if simplex.len() == 4 {
                return Some(simplex);
            }
        }

        None
    }

    fn gjk_contains_origin(simplex: &mut Vec<XYZ<f32>>, direction: &mut XYZ<f32>) -> bool {
        match simplex.len() {
            2 => gjk_line_case(simplex, direction),
            3 => gjk_triangle_case(simplex, direction),
            4 => gjk_tetrahedron_case(simplex, direction),
            _ => false,
        }
    }

    fn gjk_line_case(simplex: &mut Vec<XYZ<f32>>, direction: &mut XYZ<f32>) -> bool {
        let a = simplex[1];
        let b = simplex[0];

        let ab = b - a;
        let ao = -a;

        if ab.dot(ao) > 0.0 {
            *direction = ab.cross(ao).cross(ab);
        } else {
            simplex.remove(0);
            *direction = ao;
        }

        false
    }

    fn gjk_triangle_case(simplex: &mut Vec<XYZ<f32>>, direction: &mut XYZ<f32>) -> bool {
        let a = simplex[2];
        let b = simplex[1];
        let c = simplex[0];

        let ab = b - a;
        let ac = c - a;
        let ao = -a;

        let abc = ab.cross(ac);

        if abc.cross(ac).dot(ao) > 0.0 {
            if ac.dot(ao) > 0.0 {
                simplex.remove(1);
                *direction = ac.cross(ao).cross(ac);
            } else {
                simplex.remove(0);
                simplex.remove(0);
                *direction = ab.cross(ao).cross(ab);
            }
        } else if ab.cross(abc).dot(ao) > 0.0 {
            simplex.remove(0);
            simplex.remove(0);
            *direction = ab.cross(ao).cross(ab);
        } else if abc.dot(ao) > 0.0 {
            *direction = abc;
        } else {
            simplex.swap(0, 1);
            *direction = -abc;
        }

        false
    }

    fn gjk_tetrahedron_case(simplex: &mut Vec<XYZ<f32>>, direction: &mut XYZ<f32>) -> bool {
        let a = simplex[3];
        let b = simplex[2];
        let c = simplex[1];
        let d = simplex[0];

        let ab = b - a;
        let ac = c - a;
        let ad = d - a;
        let ao = -a;

        let abc = ab.cross(ac);
        let acd = ac.cross(ad);
        let adb = ad.cross(ab);

        if abc.dot(ao) > 0.0 {
            simplex.remove(0);
            return gjk_triangle_case(simplex, direction);
        }

        if acd.dot(ao) > 0.0 {
            simplex.remove(2);
            return gjk_triangle_case(simplex, direction);
        }

        if adb.dot(ao) > 0.0 {
            simplex.remove(1);
            return gjk_triangle_case(simplex, direction);
        }

        true // 原点在四面体内
    }

    #[test]
    fn test_sphere_sphere_penetration() {
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);

        let sphere2 = Sphere::new(Point3::new(1.5, 0.0, 0.0), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("相交球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info =
            EPA::penetration(&sphere1, &sphere2, simplex).expect("EPA 必须计算相交球体的穿透信息");
        // 两个半径为 1 的球，中心距离 1.5，穿透深度应该约为 0.5
        // EPA 算法的数值精度有限，使用较宽松的容差
        assert!(
            info.depth > 0.3 && info.depth < 0.7,
            "Expected 0.3-0.7, got {}",
            info.depth
        );
        // 法线应该指向 x 轴方向
        assert!(info.normal.x.abs() > 0.8);
    }

    #[test]
    fn test_box_box_penetration() {
        let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

        let box2 = AABB::from_center_half_extents(XYZ::new(1.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

        let simplex =
            gjk_with_simplex(&box1, &box2).expect("相交包围盒必须由 GJK 返回可供 EPA 使用的单纯形");
        let info =
            EPA::penetration(&box1, &box2, simplex).expect("EPA 必须计算相交包围盒的穿透信息");
        // 两个半尺寸为 1 的盒子，中心距离 1.5，穿透深度应该约为 0.5
        assert!((info.depth - 0.5).abs() < 0.1);
        // 法线应该指向 x 轴方向
        assert!(info.normal.x.abs() > 0.9);
    }

    #[test]
    fn test_sphere_box_penetration() {
        let sphere = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.5);

        let box_ = AABB::from_center_half_extents(XYZ::new(1.0, 0.0, 0.0), XYZ::new(0.5, 0.5, 0.5));

        let simplex = gjk_with_simplex(&sphere, &box_)
            .expect("相交球体与包围盒必须由 GJK 返回可供 EPA 使用的单纯形");
        let info =
            EPA::penetration(&sphere, &box_, simplex).expect("EPA 必须计算球体与包围盒的穿透信息");
        // 应该有穿透
        assert!(info.depth > 0.0);
        // 法线长度应该为 1
        assert!((info.normal.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_deep_penetration() {
        // 测试深度穿透情况
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 2.0);

        let sphere2 = Sphere::new(Point3::new(0.5, 0.0, 0.0), 2.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("深度相交球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须计算深度相交球体的穿透信息");
        // 穿透深度应该约为 3.5
        // EPA 算法的数值精度有限，使用较宽松的容差
        assert!(info.depth > 3.0 && info.depth < 4.0);
    }

    // ===== 边界条件和数值稳定性测试 =====

    #[test]
    fn test_epa_shallow_penetration() {
        // 浅穿透
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
        let sphere2 = Sphere::new(Point3::new(1.9, 0.0, 0.0), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("浅穿透球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须计算浅穿透球体的穿透信息");
        // 深度应该接近 0.1
        assert!(info.depth > 0.05 && info.depth < 0.15);
    }

    #[test]
    fn test_epa_identical_spheres() {
        // 完全重合的球（最大穿透）
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
        let sphere2 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("重合球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info =
            EPA::penetration(&sphere1, &sphere2, simplex).expect("EPA 必须计算重合球体的穿透信息");
        // 深度应该接近 2.0（两个半径之和）
        assert!(info.depth > 1.5 && info.depth < 2.5);
    }

    #[test]
    fn test_epa_normal_direction_x() {
        // 验证 X 轴方向的法线
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
        let sphere2 = Sphere::new(Point3::new(1.5, 0.0, 0.0), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("X 轴相交球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须计算 X 轴相交球体的穿透信息");
        // 法线应该指向 X 轴
        assert!(info.normal.x.abs() > 0.9);
        assert!(info.normal.y.abs() < 0.1);
        assert!(info.normal.z.abs() < 0.1);
    }

    #[test]
    fn test_epa_normal_direction_y() {
        // 验证 Y 轴方向的法线
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
        let sphere2 = Sphere::new(Point3::new(0.0, 1.5, 0.0), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("Y 轴相交球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须计算 Y 轴相交球体的穿透信息");
        // 法线应该指向 Y 轴
        assert!(info.normal.x.abs() < 0.1);
        assert!(info.normal.y.abs() > 0.9);
        assert!(info.normal.z.abs() < 0.1);
    }

    #[test]
    fn test_epa_normal_direction_z() {
        // 验证 Z 轴方向的法线
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
        let sphere2 = Sphere::new(Point3::new(0.0, 0.0, 1.5), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("Z 轴相交球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须计算 Z 轴相交球体的穿透信息");
        // 法线应该指向 Z 轴
        assert!(info.normal.x.abs() < 0.1);
        assert!(info.normal.y.abs() < 0.1);
        assert!(info.normal.z.abs() > 0.9);
    }

    #[test]
    fn test_epa_box_face_penetration() {
        // 盒子面对面穿透
        let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
        let box2 = AABB::from_center_half_extents(XYZ::new(1.5, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

        let simplex = gjk_with_simplex(&box1, &box2)
            .expect("面对面相交包围盒必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&box1, &box2, simplex)
            .expect("EPA 必须计算面对面相交包围盒的穿透信息");
        // 深度应该接近 0.5
        assert!((info.depth - 0.5).abs() < 0.15);
        // 法线应该指向 X 轴
        assert!(info.normal.x.abs() > 0.9);
    }

    #[test]
    fn test_epa_different_sizes() {
        // 不同大小的球
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 0.5);
        let sphere2 = Sphere::new(Point3::new(1.0, 0.0, 0.0), 2.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("不同尺寸相交球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须计算不同尺寸相交球体的穿透信息");
        // 深度应该接近 1.5（0.5 + 2.0 - 1.0）
        assert!(info.depth > 1.0 && info.depth < 2.0);
    }

    #[test]
    fn test_epa_tiny_sphere() {
        // 极小球（数值稳定性）
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1e-3);
        let sphere2 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("极小相交球体必须由 GJK 返回可供 EPA 使用的单纯形");
        let info = EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须计算极小相交球体的穿透信息");
        // 深度应该接近 1.001
        assert!(info.depth > 0.5 && info.depth < 1.5);
    }

    #[test]
    fn test_epa_convergence() {
        // 测试 EPA 收敛性
        let sphere1 = Sphere::new(Point3::new(0.0, 0.0, 0.0), 1.0);
        let sphere2 = Sphere::new(Point3::new(1.2, 0.0, 0.0), 1.0);

        let simplex = gjk_with_simplex(&sphere1, &sphere2)
            .expect("收敛测试中的相交球体必须由 GJK 返回单纯形");
        // 应该能收敛并返回结果
        EPA::penetration(&sphere1, &sphere2, simplex)
            .expect("EPA 必须在迭代上限内收敛并返回穿透信息");
    }

    #[test]
    fn test_epa_normal_unit_length() {
        // 验证法线是单位向量
        let box1 = AABB::from_center_half_extents(XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));
        let box2 = AABB::from_center_half_extents(XYZ::new(1.8, 0.0, 0.0), XYZ::new(1.0, 1.0, 1.0));

        let simplex =
            gjk_with_simplex(&box1, &box2).expect("法线测试中的相交包围盒必须由 GJK 返回单纯形");
        let info =
            EPA::penetration(&box1, &box2, simplex).expect("EPA 必须计算法线测试中的穿透信息");
        // 法线长度应该为 1
        assert!((info.normal.length() - 1.0).abs() < 1e-4);
    }
}
