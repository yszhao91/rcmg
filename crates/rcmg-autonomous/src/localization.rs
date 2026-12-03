//! 定位模块
//!
//! 位姿与有限定位数据；NDT/ICP align 保留原位姿，尚不执行配准更新。

#![allow(clippy::assign_op_pattern)]
#![allow(clippy::never_loop)]

use alloc::vec::Vec;
use rcmg_core::{Mat3, Quat, XYZ};

/// 位姿（位置 + 姿态）
#[derive(Debug, Clone, Copy)]
pub struct Pose {
    /// 位置
    pub position: XYZ<f64>,
    /// 姿态（四元数）
    pub orientation: Quat<f64>,
}

impl Pose {
    /// 创建新位姿
    pub fn new(position: XYZ<f64>, orientation: Quat<f64>) -> Self {
        Self {
            position,
            orientation,
        }
    }

    /// 创建单位位姿
    pub fn identity() -> Self {
        Self {
            position: XYZ::new(0.0, 0.0, 0.0),
            orientation: Quat::identity(),
        }
    }

    /// 仅将点加上 position；当前忽略 orientation，不是完整刚体变换。
    pub fn transform_point(&self, point: &XYZ<f64>) -> XYZ<f64> {
        // 简化版：仅应用位移
        // 完整实现需要四元数旋转
        *point + self.position
    }
}

/// NDT 体素
#[allow(dead_code)]
#[derive(Debug, Clone)]
struct NdtVoxel {
    /// 均值
    mean: XYZ<f64>,
    /// 协方差矩阵
    covariance: Mat3<f64>,
    /// 点数
    count: usize,
}

#[allow(dead_code)]
impl NdtVoxel {
    #[allow(dead_code)]
    fn new() -> Self {
        Self {
            mean: XYZ::new(0.0, 0.0, 0.0),
            covariance: Mat3::identity(),
            count: 0,
        }
    }

    #[allow(dead_code)]
    fn add_point(&mut self, point: XYZ<f64>) {
        self.mean = self.mean + point;
        self.count += 1;
    }

    #[allow(dead_code)]
    fn finalize(&mut self) {
        if self.count > 0 {
            let n = self.count as f64;
            self.mean = self.mean * (1.0 / n);
        }
    }
}

/// NDT 配置与评分入口；align 当前只返回初始位姿，不执行 NDT 优化。
pub struct NdtMatcher {
    /// 体素大小
    pub voxel_size: f64,
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 收敛阈值
    pub convergence_threshold: f64,
}

impl NdtMatcher {
    /// 创建新的 NDT 配准器
    pub fn new(voxel_size: f64, max_iterations: usize, convergence_threshold: f64) -> Self {
        Self {
            voxel_size,
            max_iterations,
            convergence_threshold,
        }
    }

    /// 保留 NDT 调用形状的占位入口，不读取两个点云。
    ///
    /// 原样返回 initial_guess；返回值不能证明 source 已配准到 target。
    pub fn align(&self, _source: &[XYZ<f64>], _target: &[XYZ<f64>], initial_guess: Pose) -> Pose {
        // 简化版：返回初始猜测
        // 完整实现需要迭代优化
        initial_guess
    }

    /// 计算配准得分
    pub fn compute_score(&self, source: &[XYZ<f64>], target: &[XYZ<f64>], pose: &Pose) -> f64 {
        let mut score = 0.0;
        let mut count = 0;

        for src_point in source {
            let transformed = pose.transform_point(src_point);

            // 找到最近的目标点
            let mut min_dist = f64::INFINITY;
            for tgt_point in target {
                let dist = self.distance(&transformed, tgt_point);
                if dist < min_dist {
                    min_dist = dist;
                }
            }

            if min_dist < self.voxel_size * 2.0 {
                score += min_dist;
                count += 1;
            }
        }

        if count > 0 {
            score / count as f64
        } else {
            f64::INFINITY
        }
    }

    fn distance(&self, p1: &XYZ<f64>, p2: &XYZ<f64>) -> f64 {
        let dx = p1.x - p2.x;
        let dy = p1.y - p2.y;
        let dz = p1.z - p2.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// ICP 对应点查询入口；align 尚未求解并应用刚体变换。
pub struct IcpMatcher {
    /// 最大迭代次数
    pub max_iterations: usize,
    /// 收敛阈值
    pub convergence_threshold: f64,
    /// 最大对应距离
    pub max_correspondence_distance: f64,
}

impl IcpMatcher {
    /// 创建新的 ICP 配准器
    pub fn new(
        max_iterations: usize,
        convergence_threshold: f64,
        max_correspondence_distance: f64,
    ) -> Self {
        Self {
            max_iterations,
            convergence_threshold,
            max_correspondence_distance,
        }
    }

    /// 查询对应点后返回原 initial_guess；当前没有迭代位姿更新。
    pub fn align(&self, source: &[XYZ<f64>], target: &[XYZ<f64>], initial_guess: Pose) -> Pose {
        let current_pose = initial_guess;

        for _iter in 0..self.max_iterations {
            // 1. 找到对应点对
            let correspondences = self.find_correspondences(source, target, &current_pose);

            if correspondences.is_empty() {
                break;
            }

            // 2. 计算变换（简化版：返回当前位姿）
            // 完整实现需要 SVD 求解最优变换
            break;
        }

        current_pose
    }

    fn find_correspondences(
        &self,
        source: &[XYZ<f64>],
        target: &[XYZ<f64>],
        pose: &Pose,
    ) -> Vec<(usize, usize)> {
        let mut correspondences = Vec::new();

        for (i, src_point) in source.iter().enumerate() {
            let transformed = pose.transform_point(src_point);

            let mut min_dist = f64::INFINITY;
            let mut best_j = 0;

            for (j, tgt_point) in target.iter().enumerate() {
                let dist = self.distance(&transformed, tgt_point);
                if dist < min_dist {
                    min_dist = dist;
                    best_j = j;
                }
            }

            if min_dist < self.max_correspondence_distance {
                correspondences.push((i, best_j));
            }
        }

        correspondences
    }

    fn distance(&self, p1: &XYZ<f64>, p2: &XYZ<f64>) -> f64 {
        let dx = p1.x - p2.x;
        let dy = p1.y - p2.y;
        let dz = p1.z - p2.z;
        (dx * dx + dy * dy + dz * dz).sqrt()
    }
}

/// 里程计
#[derive(Debug, Clone)]
pub struct Odometry {
    /// 当前位姿
    pub current_pose: Pose,
    /// 位姿历史
    pub pose_history: Vec<Pose>,
}

impl Odometry {
    /// 创建新的里程计
    pub fn new() -> Self {
        Self {
            current_pose: Pose::identity(),
            pose_history: Vec::new(),
        }
    }

    /// 只累加 delta_pose.position 并记录历史；当前不复合旋转。
    pub fn update(&mut self, delta_pose: Pose) {
        // 简化版：直接累加位移
        self.current_pose.position = self.current_pose.position + delta_pose.position;
        self.pose_history.push(self.current_pose);
    }

    /// 获取当前位姿
    pub fn get_pose(&self) -> Pose {
        self.current_pose
    }

    /// 获取位姿历史
    pub fn get_history(&self) -> &[Pose] {
        &self.pose_history
    }
}

impl Default for Odometry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pose_identity() {
        let pose = Pose::identity();
        assert!((pose.position.x).abs() < 1e-10);
        assert!((pose.position.y).abs() < 1e-10);
        assert!((pose.position.z).abs() < 1e-10);
    }

    #[test]
    fn test_pose_transform_point() {
        let pose = Pose::new(XYZ::new(1.0, 2.0, 3.0), Quat::identity());
        let point = XYZ::new(1.0, 0.0, 0.0);
        let transformed = pose.transform_point(&point);

        assert!((transformed.x - 2.0).abs() < 1e-10);
        assert!((transformed.y - 2.0).abs() < 1e-10);
        assert!((transformed.z - 3.0).abs() < 1e-10);
    }

    #[test]
    fn test_ndt_matcher_creation() {
        let matcher = NdtMatcher::new(0.5, 100, 1e-6);
        assert!((matcher.voxel_size - 0.5).abs() < 1e-10);
        assert_eq!(matcher.max_iterations, 100);
    }

    #[test]
    fn test_icp_matcher_creation() {
        let matcher = IcpMatcher::new(50, 1e-6, 1.0);
        assert_eq!(matcher.max_iterations, 50);
        assert!((matcher.max_correspondence_distance - 1.0).abs() < 1e-10);
    }

    #[test]
    fn test_odometry() {
        let mut odom = Odometry::new();

        let delta = Pose::new(XYZ::new(1.0, 0.0, 0.0), Quat::identity());
        odom.update(delta);

        let pose = odom.get_pose();
        assert!((pose.position.x - 1.0).abs() < 1e-10);
        assert_eq!(odom.get_history().len(), 1);
    }

    #[test]
    fn test_ndt_compute_score() {
        let matcher = NdtMatcher::new(0.5, 100, 1e-6);

        let source = vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0)];

        let target = vec![XYZ::new(0.1, 0.0, 0.0), XYZ::new(1.1, 0.0, 0.0)];

        let pose = Pose::identity();
        let score = matcher.compute_score(&source, &target, &pose);

        assert!(score < 0.2); // 应该很接近
    }
}
