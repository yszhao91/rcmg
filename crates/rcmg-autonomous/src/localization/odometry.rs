//! 局部刚体增量累计和有限历史；拒绝时不改变已有状态。
use super::Pose;
use alloc::vec::Vec;
use rcmg_algo::pointcloud::PointCloudError;

/// 当前机体到世界的累计姿态；历史容量由调用方明确控制。
#[derive(Debug, Clone)]
pub struct Odometry {
    /// 本地到世界的当前姿态；m。
    pub current_pose: Pose,
    /// 每次成功更新后的姿态，按时间顺序。
    pub pose_history: Vec<Pose>,
    /// 历史条目上限；达到后明确拒绝，不静默删除旧历史。
    pub maximum_history: usize,
}
impl Odometry {
    /// 默认保留最多一万次更新，超出后由调用方归档或增大额度。
    pub fn new() -> Self {
        Self::with_history_limit(10_000)
    }
    /// 指定历史上限，零表示不允许写入更新。
    pub fn with_history_limit(maximum_history: usize) -> Self {
        Self {
            current_pose: Pose::identity(),
            pose_history: Vec::new(),
            maximum_history,
        }
    }
    /// 按当前机体坐标的增量复合旋转及平移；检查失败时不写入姿态或历史。
    pub fn update(&mut self, delta_pose: Pose) -> Result<(), PointCloudError> {
        if self.pose_history.len() >= self.maximum_history {
            return Err(PointCloudError::CapacityExceeded);
        }
        let next = self.current_pose.compose(delta_pose)?;
        self.pose_history.push(next);
        self.current_pose = next;
        Ok(())
    }
    /// 当前累计姿态。
    pub fn get_pose(&self) -> Pose {
        self.current_pose
    }
    /// 借用历史，不复制。
    pub fn get_history(&self) -> &[Pose] {
        &self.pose_history
    }
}
impl Default for Odometry {
    fn default() -> Self {
        Self::new()
    }
}
