//! 工程测量（Engineering Measurement）功能
//!
//! 提供几何体的各种测量功能，包括体积、面积、质心、惯性矩等。

#![cfg_attr(not(feature = "std"), no_std)]

use rcmg_core::XYZ;

#[cfg(test)]
use rcmg_geometry::distance;

/// 测量结果
#[derive(Debug, Clone, PartialEq)]
pub struct MeasurementResult {
    /// 体积
    pub volume: f32,
    /// 表面积
    pub surface_area: f32,
    /// 质心
    pub centroid: XYZ<f32>,
    /// 惯性矩（Ixx, Iyy, Izz）
    pub inertia: XYZ<f32>,
}

/// 计算三角形网格的体积
///
/// 使用散度定理，将体积积分转换为表面积分
pub fn compute_volume(vertices: &[XYZ<f32>], faces: &[[usize; 3]]) -> f32 {
    let mut volume = 0.0;

    for face in faces {
        let v0 = vertices[face[0]];
        let v1 = vertices[face[1]];
        let v2 = vertices[face[2]];

        // 使用有向体积公式
        volume += signed_volume_of_triangle(v0, v1, v2);
    }

    volume.abs()
}

/// 计算三角形网格的表面积
pub fn compute_surface_area(vertices: &[XYZ<f32>], faces: &[[usize; 3]]) -> f32 {
    let mut area = 0.0;

    for face in faces {
        let v0 = vertices[face[0]];
        let v1 = vertices[face[1]];
        let v2 = vertices[face[2]];

        area += triangle_area(v0, v1, v2);
    }

    area
}

/// 计算三角形网格的质心
pub fn compute_centroid(vertices: &[XYZ<f32>], faces: &[[usize; 3]]) -> XYZ<f32> {
    let mut centroid = XYZ::new(0.0, 0.0, 0.0);
    let mut total_volume = 0.0;

    for face in faces {
        let v0 = vertices[face[0]];
        let v1 = vertices[face[1]];
        let v2 = vertices[face[2]];

        let vol = signed_volume_of_triangle(v0, v1, v2);
        let tetra_centroid = (v0 + v1 + v2) * 0.25; // 四面体质心

        centroid += tetra_centroid * vol;
        total_volume += vol;
    }

    if total_volume.abs() > 1e-10 {
        centroid * (1.0 / total_volume)
    } else {
        XYZ::new(0.0, 0.0, 0.0)
    }
}

/// 计算三角形网格的惯性矩
///
/// 返回 (Ixx, Iyy, Izz)
pub fn compute_inertia(vertices: &[XYZ<f32>], faces: &[[usize; 3]]) -> XYZ<f32> {
    let centroid = compute_centroid(vertices, faces);
    let mut ixx = 0.0;
    let mut iyy = 0.0;
    let mut izz = 0.0;

    for face in faces {
        let v0 = vertices[face[0]] - centroid;
        let v1 = vertices[face[1]] - centroid;
        let v2 = vertices[face[2]] - centroid;

        let vol = signed_volume_of_triangle(v0, v1, v2).abs();

        // 四面体的惯性矩（简化计算）
        let tetra_centroid = (v0 + v1 + v2) * 0.25;

        ixx += vol * (tetra_centroid.y * tetra_centroid.y + tetra_centroid.z * tetra_centroid.z);
        iyy += vol * (tetra_centroid.x * tetra_centroid.x + tetra_centroid.z * tetra_centroid.z);
        izz += vol * (tetra_centroid.x * tetra_centroid.x + tetra_centroid.y * tetra_centroid.y);
    }

    XYZ::new(ixx, iyy, izz)
}

/// 计算完整的测量结果
pub fn measure(vertices: &[XYZ<f32>], faces: &[[usize; 3]]) -> MeasurementResult {
    MeasurementResult {
        volume: compute_volume(vertices, faces),
        surface_area: compute_surface_area(vertices, faces),
        centroid: compute_centroid(vertices, faces),
        inertia: compute_inertia(vertices, faces),
    }
}

/// 计算三角形的有向体积（相对于原点）
fn signed_volume_of_triangle(v0: XYZ<f32>, v1: XYZ<f32>, v2: XYZ<f32>) -> f32 {
    // V = (1/6) * |v0 · (v1 × v2)|
    let cross = XYZ::new(
        v1.y * v2.z - v1.z * v2.y,
        v1.z * v2.x - v1.x * v2.z,
        v1.x * v2.y - v1.y * v2.x,
    );
    let dot = v0.x * cross.x + v0.y * cross.y + v0.z * cross.z;
    dot / 6.0
}

/// 计算三角形面积
fn triangle_area(v0: XYZ<f32>, v1: XYZ<f32>, v2: XYZ<f32>) -> f32 {
    let e1 = v1 - v0;
    let e2 = v2 - v0;

    let cross = XYZ::new(
        e1.y * e2.z - e1.z * e2.y,
        e1.z * e2.x - e1.x * e2.z,
        e1.x * e2.y - e1.y * e2.x,
    );

    let len = (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z).sqrt();
    len * 0.5
}

#[cfg(test)]
mod tests {
    use super::*;
    use approx::assert_relative_eq;

    #[test]
    fn test_compute_volume_cube() {
        // 单位立方体
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        let faces = vec![
            // 底面
            [0, 1, 2],
            [0, 2, 3],
            // 顶面
            [4, 6, 5],
            [4, 7, 6],
            // 前面
            [0, 5, 1],
            [0, 4, 5],
            // 后面
            [2, 7, 3],
            [2, 6, 7],
            // 左面
            [0, 3, 7],
            [0, 7, 4],
            // 右面
            [1, 5, 6],
            [1, 6, 2],
        ];

        let volume = compute_volume(&vertices, &faces);
        assert_relative_eq!(volume, 1.0, epsilon = 0.01);
    }

    #[test]
    fn test_compute_surface_area_cube() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        let faces = vec![
            [0, 1, 2],
            [0, 2, 3],
            [4, 6, 5],
            [4, 7, 6],
            [0, 5, 1],
            [0, 4, 5],
            [2, 7, 3],
            [2, 6, 7],
            [0, 3, 7],
            [0, 7, 4],
            [1, 5, 6],
            [1, 6, 2],
        ];

        let area = compute_surface_area(&vertices, &faces);
        assert_relative_eq!(area, 6.0, epsilon = 0.01);
    }

    #[test]
    fn test_compute_centroid_cube() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        let faces = vec![
            [0, 1, 2],
            [0, 2, 3],
            [4, 6, 5],
            [4, 7, 6],
            [0, 5, 1],
            [0, 4, 5],
            [2, 7, 3],
            [2, 6, 7],
            [0, 3, 7],
            [0, 7, 4],
            [1, 5, 6],
            [1, 6, 2],
        ];

        let centroid = compute_centroid(&vertices, &faces);
        assert_relative_eq!(centroid.x, 0.5, epsilon = 0.01);
        assert_relative_eq!(centroid.y, 0.5, epsilon = 0.01);
        assert_relative_eq!(centroid.z, 0.5, epsilon = 0.01);
    }

    #[test]
    fn test_triangle_area() {
        let v0 = XYZ::new(0.0, 0.0, 0.0);
        let v1 = XYZ::new(1.0, 0.0, 0.0);
        let v2 = XYZ::new(0.0, 1.0, 0.0);

        let area = triangle_area(v0, v1, v2);
        assert_relative_eq!(area, 0.5, epsilon = 1e-5);
    }

    #[test]
    fn test_distance() {
        let p0 = XYZ::new(0.0, 0.0, 0.0);
        let p1 = XYZ::new(3.0, 4.0, 0.0);

        let dist = distance::point_to_point(p0, p1);
        assert_relative_eq!(dist, 5.0, epsilon = 1e-5);
    }

    #[test]
    fn test_distance_point_to_plane() {
        use rcmg_geometry::Plane;
        let point = XYZ::new(0.0, 0.0, 5.0);
        let plane = Plane::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));

        let dist = distance::point_to_plane(point, &plane);
        assert_relative_eq!(dist, 5.0, epsilon = 1e-5);
    }

    #[test]
    fn test_distance_point_to_segment() {
        let point = XYZ::new(0.5, 1.0, 0.0);
        let seg_start = XYZ::new(0.0, 0.0, 0.0);
        let seg_end = XYZ::new(1.0, 0.0, 0.0);

        let dist = distance::point_to_segment(point, seg_start, seg_end);
        assert_relative_eq!(dist, 1.0, epsilon = 1e-5);
    }

    #[test]
    fn test_measure_cube() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        let faces = vec![
            [0, 1, 2],
            [0, 2, 3],
            [4, 6, 5],
            [4, 7, 6],
            [0, 5, 1],
            [0, 4, 5],
            [2, 7, 3],
            [2, 6, 7],
            [0, 3, 7],
            [0, 7, 4],
            [1, 5, 6],
            [1, 6, 2],
        ];

        let result = measure(&vertices, &faces);
        assert_relative_eq!(result.volume, 1.0, epsilon = 0.01);
        assert_relative_eq!(result.surface_area, 6.0, epsilon = 0.01);
        assert_relative_eq!(result.centroid.x, 0.5, epsilon = 0.01);
        assert_relative_eq!(result.centroid.y, 0.5, epsilon = 0.01);
        assert_relative_eq!(result.centroid.z, 0.5, epsilon = 0.01);
    }

    #[test]
    fn test_compute_inertia() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
            XYZ::new(1.0, 0.0, 1.0),
            XYZ::new(1.0, 1.0, 1.0),
            XYZ::new(0.0, 1.0, 1.0),
        ];

        let faces = vec![
            [0, 1, 2],
            [0, 2, 3],
            [4, 6, 5],
            [4, 7, 6],
            [0, 5, 1],
            [0, 4, 5],
            [2, 7, 3],
            [2, 6, 7],
            [0, 3, 7],
            [0, 7, 4],
            [1, 5, 6],
            [1, 6, 2],
        ];

        let inertia = compute_inertia(&vertices, &faces);
        // 惯性矩应该是正数
        assert!(inertia.x > 0.0);
        assert!(inertia.y > 0.0);
        assert!(inertia.z > 0.0);
    }

    #[test]
    fn test_compute_volume_empty() {
        // 边界条件：空网格
        let vertices: Vec<XYZ<f32>> = vec![];
        let faces: Vec<[usize; 3]> = vec![];

        let volume = compute_volume(&vertices, &faces);
        assert_eq!(volume, 0.0);
    }

    #[test]
    fn test_compute_surface_area_empty() {
        // 边界条件：空网格
        let vertices: Vec<XYZ<f32>> = vec![];
        let faces: Vec<[usize; 3]> = vec![];

        let area = compute_surface_area(&vertices, &faces);
        assert_eq!(area, 0.0);
    }

    #[test]
    fn test_compute_centroid_empty() {
        // 边界条件：空网格
        let vertices: Vec<XYZ<f32>> = vec![];
        let faces: Vec<[usize; 3]> = vec![];

        let centroid = compute_centroid(&vertices, &faces);
        assert_eq!(centroid, XYZ::new(0.0, 0.0, 0.0));
    }

    #[test]
    fn test_triangle_area_degenerate() {
        // 边界条件：退化三角形（三点共线）
        let v0 = XYZ::new(0.0, 0.0, 0.0);
        let v1 = XYZ::new(1.0, 0.0, 0.0);
        let v2 = XYZ::new(2.0, 0.0, 0.0);

        let area = triangle_area(v0, v1, v2);
        assert_relative_eq!(area, 0.0, epsilon = 1e-5);
    }

    #[test]
    fn test_triangle_area_zero() {
        // 边界条件：零面积三角形（重合点）
        let v0 = XYZ::new(0.0, 0.0, 0.0);
        let v1 = XYZ::new(0.0, 0.0, 0.0);
        let v2 = XYZ::new(0.0, 0.0, 0.0);

        let area = triangle_area(v0, v1, v2);
        assert_eq!(area, 0.0);
    }

    #[test]
    fn test_compute_volume_single_triangle() {
        // 边界条件：单个三角形
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let faces = vec![[0, 1, 2]];

        let volume = compute_volume(&vertices, &faces);
        assert!(volume >= 0.0);
    }

    #[test]
    fn test_compute_volume_very_small() {
        // 数值稳定性：极小立方体
        let scale = 1e-6;
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(scale, 0.0, 0.0),
            XYZ::new(scale, scale, 0.0),
            XYZ::new(0.0, scale, 0.0),
            XYZ::new(0.0, 0.0, scale),
            XYZ::new(scale, 0.0, scale),
            XYZ::new(scale, scale, scale),
            XYZ::new(0.0, scale, scale),
        ];

        let faces = vec![
            [0, 1, 2],
            [0, 2, 3],
            [4, 6, 5],
            [4, 7, 6],
            [0, 5, 1],
            [0, 4, 5],
            [2, 7, 3],
            [2, 6, 7],
            [0, 3, 7],
            [0, 7, 4],
            [1, 5, 6],
            [1, 6, 2],
        ];

        let volume = compute_volume(&vertices, &faces);
        assert!(volume > 0.0);
        assert_relative_eq!(volume, scale * scale * scale, epsilon = 1e-15);
    }

    #[test]
    fn test_compute_volume_large() {
        // 数值稳定性：大立方体
        let scale = 1000.0;
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(scale, 0.0, 0.0),
            XYZ::new(scale, scale, 0.0),
            XYZ::new(0.0, scale, 0.0),
            XYZ::new(0.0, 0.0, scale),
            XYZ::new(scale, 0.0, scale),
            XYZ::new(scale, scale, scale),
            XYZ::new(0.0, scale, scale),
        ];

        let faces = vec![
            [0, 1, 2],
            [0, 2, 3],
            [4, 6, 5],
            [4, 7, 6],
            [0, 5, 1],
            [0, 4, 5],
            [2, 7, 3],
            [2, 6, 7],
            [0, 3, 7],
            [0, 7, 4],
            [1, 5, 6],
            [1, 6, 2],
        ];

        let volume = compute_volume(&vertices, &faces);
        assert_relative_eq!(volume, scale * scale * scale, epsilon = 1.0);
    }

    #[test]
    fn test_distance_zero() {
        // 边界条件：零距离
        let p0 = XYZ::new(1.0, 2.0, 3.0);
        let p1 = XYZ::new(1.0, 2.0, 3.0);

        let dist = distance::point_to_point(p0, p1);
        assert_eq!(dist, 0.0);
    }

    #[test]
    fn test_distance_point_to_segment_on_segment() {
        // 边界条件：点在线段上
        let point = XYZ::new(0.5, 0.0, 0.0);
        let seg_start = XYZ::new(0.0, 0.0, 0.0);
        let seg_end = XYZ::new(1.0, 0.0, 0.0);

        let dist = distance::point_to_segment(point, seg_start, seg_end);
        assert_relative_eq!(dist, 0.0, epsilon = 1e-5);
    }

    #[test]
    fn test_distance_point_to_plane_on_plane() {
        // 边界条件：点在平面上
        use rcmg_geometry::Plane;
        let point = XYZ::new(1.0, 2.0, 0.0);
        let plane = Plane::new(XYZ::ZERO, XYZ::new(0.0, 0.0, 1.0));

        let dist = distance::point_to_plane(point, &plane);
        assert_relative_eq!(dist, 0.0, epsilon = 1e-5);
    }

    #[test]
    fn test_compute_centroid_offset() {
        // 测试偏移立方体的质心
        let offset = XYZ::new(10.0, 20.0, 30.0);
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0) + offset,
            XYZ::new(1.0, 0.0, 0.0) + offset,
            XYZ::new(1.0, 1.0, 0.0) + offset,
            XYZ::new(0.0, 1.0, 0.0) + offset,
            XYZ::new(0.0, 0.0, 1.0) + offset,
            XYZ::new(1.0, 0.0, 1.0) + offset,
            XYZ::new(1.0, 1.0, 1.0) + offset,
            XYZ::new(0.0, 1.0, 1.0) + offset,
        ];

        let faces = vec![
            [0, 1, 2],
            [0, 2, 3],
            [4, 6, 5],
            [4, 7, 6],
            [0, 5, 1],
            [0, 4, 5],
            [2, 7, 3],
            [2, 6, 7],
            [0, 3, 7],
            [0, 7, 4],
            [1, 5, 6],
            [1, 6, 2],
        ];

        let centroid = compute_centroid(&vertices, &faces);
        assert_relative_eq!(centroid.x, 10.5, epsilon = 0.01);
        assert_relative_eq!(centroid.y, 20.5, epsilon = 0.01);
        assert_relative_eq!(centroid.z, 30.5, epsilon = 0.01);
    }
}
