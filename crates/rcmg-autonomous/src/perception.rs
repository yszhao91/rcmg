//! 感知模块
//!
//! 提供点云处理、目标检测、地面分割等感知算法。

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

/// 点云点
#[derive(Debug, Clone, Copy)]
pub struct Point3D {
    /// 位置
    pub position: XYZ<f64>,
    /// 强度
    pub intensity: f64,
}

impl Point3D {
    /// 创建新点
    pub fn new(x: f64, y: f64, z: f64, intensity: f64) -> Self {
        Self {
            position: XYZ::new(x, y, z),
            intensity,
        }
    }
}

/// 3D 边界框
#[derive(Debug, Clone, Copy)]
pub struct BoundingBox3D {
    /// 中心位置
    pub center: XYZ<f64>,
    /// 尺寸（长宽高）
    pub size: XYZ<f64>,
    /// 旋转角度（绕 Z 轴）
    pub rotation: f64,
}

impl BoundingBox3D {
    /// 创建新边界框
    pub fn new(center: XYZ<f64>, size: XYZ<f64>, rotation: f64) -> Self {
        Self {
            center,
            size,
            rotation,
        }
    }

    /// 计算体积
    pub fn volume(&self) -> f64 {
        self.size.x * self.size.y * self.size.z
    }

    /// 检查点是否在边界框内（简化版，不考虑旋转）
    pub fn contains(&self, point: &XYZ<f64>) -> bool {
        let half_size = XYZ::new(self.size.x / 2.0, self.size.y / 2.0, self.size.z / 2.0);
        let min = XYZ::new(
            self.center.x - half_size.x,
            self.center.y - half_size.y,
            self.center.z - half_size.z,
        );
        let max = XYZ::new(
            self.center.x + half_size.x,
            self.center.y + half_size.y,
            self.center.z + half_size.z,
        );

        point.x >= min.x
            && point.x <= max.x
            && point.y >= min.y
            && point.y <= max.y
            && point.z >= min.z
            && point.z <= max.z
    }
}

/// 地面分割器（RANSAC 算法）
pub struct GroundSegmentation {
    /// 地面高度阈值
    pub height_threshold: f64,
    /// RANSAC 迭代次数
    pub max_iterations: usize,
}

impl GroundSegmentation {
    /// 创建新的地面分割器
    pub fn new(height_threshold: f64, max_iterations: usize) -> Self {
        Self {
            height_threshold,
            max_iterations,
        }
    }

    /// 分割地面点
    ///
    /// 返回 (地面点索引, 非地面点索引)
    pub fn segment(&self, points: &[Point3D]) -> (Vec<usize>, Vec<usize>) {
        let mut ground_indices = Vec::new();
        let mut non_ground_indices = Vec::new();

        // 简化版：直接使用高度阈值
        for (i, point) in points.iter().enumerate() {
            if point.position.z < self.height_threshold {
                ground_indices.push(i);
            } else {
                non_ground_indices.push(i);
            }
        }

        (ground_indices, non_ground_indices)
    }
}

/// 聚类算法（欧几里得聚类）
pub struct EuclideanClustering {
    /// 聚类距离阈值
    pub distance_threshold: f64,
    /// 最小聚类点数
    pub min_cluster_size: usize,
    /// 最大聚类点数
    pub max_cluster_size: usize,
}

impl EuclideanClustering {
    /// 创建新的聚类器
    pub fn new(distance_threshold: f64, min_cluster_size: usize, max_cluster_size: usize) -> Self {
        Self {
            distance_threshold,
            min_cluster_size,
            max_cluster_size,
        }
    }

    /// 执行聚类
    ///
    /// 返回聚类结果，每个聚类是一组点索引
    pub fn cluster(&self, points: &[Point3D]) -> Vec<Vec<usize>> {
        let mut clusters = Vec::new();
        let mut visited = vec![false; points.len()];

        for i in 0..points.len() {
            if visited[i] {
                continue;
            }

            let mut cluster = Vec::new();
            self.expand_cluster(points, i, &mut visited, &mut cluster);

            if cluster.len() >= self.min_cluster_size && cluster.len() <= self.max_cluster_size {
                clusters.push(cluster);
            }
        }

        clusters
    }

    fn expand_cluster(
        &self,
        points: &[Point3D],
        seed_index: usize,
        visited: &mut [bool],
        cluster: &mut Vec<usize>,
    ) {
        let mut queue = Vec::new();
        queue.push(seed_index);
        visited[seed_index] = true;

        while let Some(current_index) = queue.pop() {
            cluster.push(current_index);

            for (i, point) in points.iter().enumerate() {
                if visited[i] {
                    continue;
                }

                let distance = self.distance(&points[current_index].position, &point.position);
                if distance < self.distance_threshold {
                    visited[i] = true;
                    queue.push(i);
                }
            }
        }
    }

    fn distance(&self, p1: &XYZ<f64>, p2: &XYZ<f64>) -> f64 {
        let dx = p1.x - p2.x;
        let dy = p1.y - p2.y;
        let dz = p1.z - p2.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// 目标检测器
pub struct ObjectDetector {
    /// 地面分割器
    pub ground_segmentation: GroundSegmentation,
    /// 聚类器
    pub clustering: EuclideanClustering,
}

impl ObjectDetector {
    /// 创建新的目标检测器
    pub fn new(
        height_threshold: f64,
        distance_threshold: f64,
        min_cluster_size: usize,
        max_cluster_size: usize,
    ) -> Self {
        Self {
            ground_segmentation: GroundSegmentation::new(height_threshold, 100),
            clustering: EuclideanClustering::new(
                distance_threshold,
                min_cluster_size,
                max_cluster_size,
            ),
        }
    }

    /// 检测目标
    ///
    /// 返回检测到的边界框列表
    pub fn detect(&self, points: &[Point3D]) -> Vec<BoundingBox3D> {
        // 1. 分割地面
        let (_ground_indices, non_ground_indices) = self.ground_segmentation.segment(points);

        // 2. 提取非地面点
        let non_ground_points: Vec<Point3D> =
            non_ground_indices.iter().map(|&i| points[i]).collect();

        // 3. 聚类
        let clusters = self.clustering.cluster(&non_ground_points);

        // 4. 为每个聚类生成边界框
        let mut bboxes = Vec::new();
        for cluster in clusters {
            if let Some(bbox) = self.compute_bounding_box(&non_ground_points, &cluster) {
                bboxes.push(bbox);
            }
        }

        bboxes
    }

    fn compute_bounding_box(&self, points: &[Point3D], cluster: &[usize]) -> Option<BoundingBox3D> {
        if cluster.is_empty() {
            return None;
        }

        // 计算边界框（AABB）
        let mut min_x = f64::INFINITY;
        let mut max_x = f64::NEG_INFINITY;
        let mut min_y = f64::INFINITY;
        let mut max_y = f64::NEG_INFINITY;
        let mut min_z = f64::INFINITY;
        let mut max_z = f64::NEG_INFINITY;

        for &i in cluster {
            let p = &points[i].position;
            min_x = min_x.min(p.x);
            max_x = max_x.max(p.x);
            min_y = min_y.min(p.y);
            max_y = max_y.max(p.y);
            min_z = min_z.min(p.z);
            max_z = max_z.max(p.z);
        }

        let center = XYZ::new(
            (min_x + max_x) / 2.0,
            (min_y + max_y) / 2.0,
            (min_z + max_z) / 2.0,
        );
        let size = XYZ::new(max_x - min_x, max_y - min_y, max_z - min_z);

        Some(BoundingBox3D::new(center, size, 0.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_point3d_creation() {
        let point = Point3D::new(1.0, 2.0, 3.0, 0.5);
        assert!((point.position.x - 1.0).abs() < 1e-10);
        assert!((point.position.y - 2.0).abs() < 1e-10);
        assert!((point.position.z - 3.0).abs() < 1e-10);
        assert!((point.intensity - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_bounding_box_volume() {
        let bbox = BoundingBox3D::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 3.0, 4.0), 0.0);
        assert!((bbox.volume() - 24.0).abs() < 1e-10);
    }

    #[test]
    fn test_bounding_box_contains() {
        let bbox = BoundingBox3D::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 2.0, 2.0), 0.0);

        assert!(bbox.contains(&XYZ::new(0.0, 0.0, 0.0)));
        assert!(bbox.contains(&XYZ::new(0.5, 0.5, 0.5)));
        assert!(!bbox.contains(&XYZ::new(2.0, 2.0, 2.0)));
    }

    #[test]
    fn test_ground_segmentation() {
        let points = vec![
            Point3D::new(0.0, 0.0, 0.1, 1.0), // 地面点
            Point3D::new(1.0, 1.0, 0.2, 1.0), // 地面点
            Point3D::new(2.0, 2.0, 1.5, 1.0), // 非地面点
            Point3D::new(3.0, 3.0, 2.0, 1.0), // 非地面点
        ];

        let segmentation = GroundSegmentation::new(0.5, 100);
        let (ground, non_ground) = segmentation.segment(&points);

        assert_eq!(ground.len(), 2);
        assert_eq!(non_ground.len(), 2);
    }

    #[test]
    fn test_euclidean_clustering() {
        let points = vec![
            Point3D::new(0.0, 0.0, 1.0, 1.0),
            Point3D::new(0.1, 0.1, 1.0, 1.0),
            Point3D::new(5.0, 5.0, 1.0, 1.0),
            Point3D::new(5.1, 5.1, 1.0, 1.0),
        ];

        let clustering = EuclideanClustering::new(0.5, 1, 10);
        let clusters = clustering.cluster(&points);

        assert_eq!(clusters.len(), 2);
    }

    #[test]
    fn test_object_detector() {
        let points = vec![
            Point3D::new(0.0, 0.0, 0.1, 1.0), // 地面
            Point3D::new(1.0, 1.0, 1.5, 1.0), // 目标 1
            Point3D::new(1.1, 1.1, 1.6, 1.0), // 目标 1
            Point3D::new(5.0, 5.0, 2.0, 1.0), // 目标 2
            Point3D::new(5.1, 5.1, 2.1, 1.0), // 目标 2
        ];

        let detector = ObjectDetector::new(0.5, 0.5, 2, 100);
        let bboxes = detector.detect(&points);

        assert_eq!(bboxes.len(), 2);
    }
}
