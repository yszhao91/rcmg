//! 偏移算法
//!
//! 提供几何体的偏移操作：
//! - 曲线偏移
//! - 曲面偏移

#![allow(clippy::assign_op_pattern)]
//! - 实体偏移（壳偏移）

extern crate alloc;
use alloc::{vec, vec::Vec};
use rcmg_core::{FloatScalar, XYZ};

/// 曲线偏移结果
#[derive(Debug, Clone)]
pub struct OffsetCurve<T: FloatScalar> {
    /// 偏移后的采样点
    pub points: Vec<XYZ<T>>,
    /// 偏移距离
    pub distance: T,
}

/// 曲线偏移
///
/// 将曲线沿法向量方向偏移指定距离
pub fn offset_curve<T: FloatScalar>(
    points: &[XYZ<T>],
    distance: T,
    normal: XYZ<T>,
) -> OffsetCurve<T> {
    let mut offset_points = Vec::with_capacity(points.len());

    for point in points {
        let offset_point = *point + normal * distance;
        offset_points.push(offset_point);
    }

    OffsetCurve {
        points: offset_points,
        distance,
    }
}

/// 平面曲线偏移（2D）
///
/// 对于平面曲线，沿垂直于切向量的方向偏移
pub fn offset_planar_curve<T: FloatScalar>(points: &[XYZ<T>], distance: T) -> OffsetCurve<T> {
    let mut offset_points = Vec::with_capacity(points.len());

    for i in 0..points.len() {
        let prev_idx = if i == 0 { points.len() - 1 } else { i - 1 };
        let next_idx = if i == points.len() - 1 { 0 } else { i + 1 };

        let prev = points[prev_idx];
        let curr = points[i];
        let next = points[next_idx];

        // 计算切向量
        let tangent1 = (curr - prev).normalize();
        let tangent2 = (next - curr).normalize();

        // 平均切向量
        let avg_tangent = (tangent1 + tangent2).normalize();

        // 法向量（2D 情况下，垂直于切向量）
        let normal = XYZ::new(T::zero() - avg_tangent.y, avg_tangent.x, T::zero());

        let offset_point = curr + normal * distance;
        offset_points.push(offset_point);
    }

    OffsetCurve {
        points: offset_points,
        distance,
    }
}

/// 曲面偏移结果
#[derive(Debug, Clone)]
pub struct OffsetSurface<T: FloatScalar> {
    /// 偏移后的采样点网格
    pub points: Vec<Vec<XYZ<T>>>,
    /// 偏移距离
    pub distance: T,
}

/// 曲面偏移
///
/// 将曲面沿法向量方向偏移指定距离
pub fn offset_surface<T: FloatScalar>(
    points: &[Vec<XYZ<T>>],
    normals: &[Vec<XYZ<T>>],
    distance: T,
) -> OffsetSurface<T> {
    let mut offset_points = Vec::with_capacity(points.len());

    for (row_points, row_normals) in points.iter().zip(normals.iter()) {
        let mut offset_row = Vec::with_capacity(row_points.len());

        for (point, normal) in row_points.iter().zip(row_normals.iter()) {
            let offset_point = *point + *normal * distance;
            offset_row.push(offset_point);
        }

        offset_points.push(offset_row);
    }

    OffsetSurface {
        points: offset_points,
        distance,
    }
}

/// 实体偏移（壳偏移）
///
/// 对实体的所有面进行偏移，生成新的实体
pub fn offset_solid<T: FloatScalar>(
    vertices: &[XYZ<T>],
    faces: &[Vec<usize>],
    distance: T,
) -> (Vec<XYZ<T>>, Vec<Vec<usize>>) {
    // 计算每个顶点的平均法向量
    let mut vertex_normals = vec![XYZ::new(T::zero(), T::zero(), T::zero()); vertices.len()];
    let mut vertex_counts = vec![0; vertices.len()];

    for face in faces {
        if face.len() < 3 {
            continue;
        }

        // 计算面法向量
        let v0 = vertices[face[0]];
        let v1 = vertices[face[1]];
        let v2 = vertices[face[2]];

        let edge1 = v1 - v0;
        let edge2 = v2 - v0;
        let normal = edge1.cross(edge2).normalize();

        // 累加到顶点法向量
        for &vertex_idx in face {
            vertex_normals[vertex_idx] = vertex_normals[vertex_idx] + normal;
            vertex_counts[vertex_idx] += 1;
        }
    }

    // 归一化顶点法向量
    for i in 0..vertices.len() {
        if vertex_counts[i] > 0 {
            let count = T::from_f32(vertex_counts[i] as f32);
            vertex_normals[i] = vertex_normals[i] * (T::one() / count);
            vertex_normals[i] = vertex_normals[i].normalize();
        }
    }

    // 偏移顶点
    let offset_vertices: Vec<XYZ<T>> = vertices
        .iter()
        .zip(vertex_normals.iter())
        .map(|(v, n)| *v + *n * distance)
        .collect();

    // 面的拓扑保持不变
    let offset_faces = faces.to_vec();

    (offset_vertices, offset_faces)
}

/// 自适应偏移
///
/// 根据曲率自适应调整偏移距离
pub fn adaptive_offset_curve<T: FloatScalar>(
    points: &[XYZ<T>],
    base_distance: T,
    curvature_factor: T,
) -> OffsetCurve<T> {
    let mut offset_points = Vec::with_capacity(points.len());

    for i in 0..points.len() {
        let prev_idx = if i == 0 { points.len() - 1 } else { i - 1 };
        let next_idx = if i == points.len() - 1 { 0 } else { i + 1 };

        let prev = points[prev_idx];
        let curr = points[i];
        let next = points[next_idx];

        // 计算曲率（简化）
        let edge1 = (curr - prev).normalize();
        let edge2 = (next - curr).normalize();
        let curvature = (edge2 - edge1).length();

        // 根据曲率调整偏移距离
        let adjusted_distance = base_distance * (T::one() + curvature * curvature_factor);

        // 计算法向量
        let tangent = (edge1 + edge2).normalize();
        let normal = XYZ::new(T::zero() - tangent.y, tangent.x, T::zero());

        let offset_point = curr + normal * adjusted_distance;
        offset_points.push(offset_point);
    }

    OffsetCurve {
        points: offset_points,
        distance: base_distance,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_offset_curve() {
        let points = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ];

        let normal = XYZ::new(0.0, 1.0, 0.0);
        let result = offset_curve(&points, 0.5, normal);

        assert_eq!(result.points.len(), 3);
        assert!((result.points[0].y - 0.5_f32).abs() < 1e-6);
    }

    #[test]
    fn test_offset_planar_curve() {
        let points = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
        ];

        let result = offset_planar_curve(&points, 0.1);

        assert_eq!(result.points.len(), 4);
        assert_eq!(result.distance, 0.1);
    }

    #[test]
    fn test_offset_surface() {
        let points = vec![
            vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)],
            vec![XYZ::new(0.0, 1.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
        ];

        let normals = vec![
            vec![XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 0.0, 1.0)],
            vec![XYZ::new(0.0, 0.0, 1.0), XYZ::new(0.0, 0.0, 1.0)],
        ];

        let result = offset_surface(&points, &normals, 0.5);

        assert_eq!(result.points.len(), 2);
        assert_eq!(result.points[0].len(), 2);
        assert!((result.points[0][0].z - 0.5_f32).abs() < 1e-6);
    }

    #[test]
    fn test_offset_solid() {
        let vertices = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.5, 1.0, 0.0),
        ];

        let faces = vec![vec![0, 1, 2]];

        let (offset_vertices, offset_faces) = offset_solid(&vertices, &faces, 0.1);

        assert_eq!(offset_vertices.len(), 3);
        assert_eq!(offset_faces.len(), 1);
    }

    #[test]
    fn test_adaptive_offset() {
        let points = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.5, 0.5, 0.0),
            XYZ::new(2.0, 1.0, 0.0),
        ];

        let result = adaptive_offset_curve(&points, 0.1, 0.5);

        assert_eq!(result.points.len(), 4);
    }

    #[test]
    fn test_offset_curve_zero_distance() {
        let points = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let normal = XYZ::new(0.0, 1.0, 0.0);
        let result = offset_curve(&points, 0.0, normal);

        assert_eq!(result.points.len(), 2);
        assert!((result.points[0] - points[0]).length() < 1e-6);
    }

    #[test]
    fn test_offset_curve_negative_distance() {
        let points = vec![XYZ::new(0.0_f32, 0.0, 0.0)];
        let normal = XYZ::new(0.0_f32, 1.0, 0.0);
        let result = offset_curve(&points, -0.5_f32, normal);

        assert_eq!(result.points.len(), 1);
        assert!((result.points[0].y + 0.5_f32).abs() < 1e-6);
    }

    #[test]
    fn test_offset_curve_empty() {
        let points: Vec<XYZ<f32>> = vec![];
        let normal = XYZ::new(0.0, 1.0, 0.0);
        let result = offset_curve(&points, 0.5, normal);

        assert_eq!(result.points.len(), 0);
    }

    #[test]
    fn test_offset_planar_curve_single_point() {
        let points = vec![XYZ::new(0.0, 0.0, 0.0)];
        let result = offset_planar_curve(&points, 0.1);

        assert_eq!(result.points.len(), 1);
    }

    #[test]
    fn test_offset_surface_empty() {
        let points: Vec<Vec<XYZ<f32>>> = vec![];
        let normals: Vec<Vec<XYZ<f32>>> = vec![];
        let result = offset_surface(&points, &normals, 0.5);

        assert_eq!(result.points.len(), 0);
    }

    #[test]
    fn test_offset_solid_empty_faces() {
        let vertices = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
        let faces: Vec<Vec<usize>> = vec![];

        let (offset_vertices, offset_faces) = offset_solid(&vertices, &faces, 0.1);

        assert_eq!(offset_vertices.len(), 2);
        assert_eq!(offset_faces.len(), 0);
    }

    #[test]
    fn test_offset_solid_degenerate_face() {
        let vertices = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];
        let faces = vec![vec![0, 1]];

        let (offset_vertices, _) = offset_solid(&vertices, &faces, 0.1);

        assert_eq!(offset_vertices.len(), 2);
    }

    #[test]
    fn test_adaptive_offset_zero_curvature_factor() {
        let points = vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ];

        let result = adaptive_offset_curve(&points, 0.1, 0.0);

        assert_eq!(result.points.len(), 3);
        assert_eq!(result.distance, 0.1);
    }

    #[test]
    fn test_offset_curve_clone() {
        let curve = OffsetCurve {
            points: vec![XYZ::new(0.0, 0.0, 0.0)],
            distance: 0.5,
        };

        let cloned = curve.clone();
        assert_eq!(cloned.points.len(), 1);
        assert_eq!(cloned.distance, 0.5);
    }

    #[test]
    fn test_offset_surface_clone() {
        let surface = OffsetSurface {
            points: vec![vec![XYZ::new(0.0, 0.0, 0.0)]],
            distance: 0.5,
        };

        let cloned = surface.clone();
        assert_eq!(cloned.points.len(), 1);
        assert_eq!(cloned.distance, 0.5);
    }
}
