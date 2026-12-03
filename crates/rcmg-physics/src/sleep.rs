/// 休眠系统
///
/// 管理刚体的休眠和唤醒状态，优化物理仿真性能
use rcmg_core::XYZ;

/// 休眠状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SleepState {
    /// 活跃状态
    Awake,
    /// 休眠状态
    Sleeping,
}

/// 休眠配置
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SleepConfig {
    /// 线速度阈值（低于此值可能进入休眠）
    pub linear_threshold: f32,
    /// 角速度阈值（低于此值可能进入休眠）
    pub angular_threshold: f32,
    /// 休眠时间阈值（秒，持续低速运动多久后进入休眠）
    pub time_threshold: f32,
}

impl SleepConfig {
    /// 创建新的休眠配置
    pub fn new(linear_threshold: f32, angular_threshold: f32, time_threshold: f32) -> Self {
        Self {
            linear_threshold,
            angular_threshold,
            time_threshold,
        }
    }

    /// 默认配置
    pub fn default_config() -> Self {
        Self {
            linear_threshold: 0.1,  // 0.1 m/s
            angular_threshold: 0.1, // 0.1 rad/s
            time_threshold: 0.5,    // 0.5 秒
        }
    }

    /// 严格配置（更容易进入休眠）
    pub fn strict() -> Self {
        Self {
            linear_threshold: 0.05,
            angular_threshold: 0.05,
            time_threshold: 0.3,
        }
    }

    /// 宽松配置（不容易进入休眠）
    pub fn relaxed() -> Self {
        Self {
            linear_threshold: 0.2,
            angular_threshold: 0.2,
            time_threshold: 1.0,
        }
    }
}

impl Default for SleepConfig {
    fn default() -> Self {
        Self::default_config()
    }
}

/// 休眠追踪器
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SleepTracker {
    /// 当前状态
    pub state: SleepState,
    /// 低速运动累计时间（秒）
    pub low_motion_time: f32,
    /// 配置
    pub config: SleepConfig,
}

impl SleepTracker {
    /// 创建新的休眠追踪器
    pub fn new(config: SleepConfig) -> Self {
        Self {
            state: SleepState::Awake,
            low_motion_time: 0.0,
            config,
        }
    }

    /// 更新休眠状态
    ///
    /// # 参数
    /// - `linear_velocity`: 线速度
    /// - `angular_velocity`: 角速度
    /// - `dt`: 时间步长（秒）
    ///
    /// # 返回
    /// 是否发生状态变化
    pub fn update(
        &mut self,
        linear_velocity: XYZ<f32>,
        angular_velocity: XYZ<f32>,
        dt: f32,
    ) -> bool {
        let linear_speed = (linear_velocity.x * linear_velocity.x
            + linear_velocity.y * linear_velocity.y
            + linear_velocity.z * linear_velocity.z)
            .sqrt();
        let angular_speed = (angular_velocity.x * angular_velocity.x
            + angular_velocity.y * angular_velocity.y
            + angular_velocity.z * angular_velocity.z)
            .sqrt();

        let is_low_motion = linear_speed < self.config.linear_threshold
            && angular_speed < self.config.angular_threshold;

        let old_state = self.state;

        match self.state {
            SleepState::Awake => {
                if is_low_motion {
                    self.low_motion_time += dt;
                    if self.low_motion_time >= self.config.time_threshold {
                        self.state = SleepState::Sleeping;
                    }
                } else {
                    self.low_motion_time = 0.0;
                }
            }
            SleepState::Sleeping => {
                // 休眠状态下不更新计时器
            }
        }

        old_state != self.state
    }

    /// 强制唤醒
    pub fn wake(&mut self) {
        self.state = SleepState::Awake;
        self.low_motion_time = 0.0;
    }

    /// 强制休眠
    pub fn sleep(&mut self) {
        self.state = SleepState::Sleeping;
    }

    /// 是否处于休眠状态
    pub fn is_sleeping(&self) -> bool {
        self.state == SleepState::Sleeping
    }

    /// 是否处于活跃状态
    pub fn is_awake(&self) -> bool {
        self.state == SleepState::Awake
    }

    /// 重置追踪器
    pub fn reset(&mut self) {
        self.state = SleepState::Awake;
        self.low_motion_time = 0.0;
    }
}

impl Default for SleepTracker {
    fn default() -> Self {
        Self::new(SleepConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sleep_config_creation() {
        let config = SleepConfig::new(0.1, 0.1, 0.5);
        assert_eq!(config.linear_threshold, 0.1);
        assert_eq!(config.angular_threshold, 0.1);
        assert_eq!(config.time_threshold, 0.5);
    }

    #[test]
    fn test_sleep_config_presets() {
        let default = SleepConfig::default_config();
        assert_eq!(default.linear_threshold, 0.1);

        let strict = SleepConfig::strict();
        assert_eq!(strict.linear_threshold, 0.05);

        let relaxed = SleepConfig::relaxed();
        assert_eq!(relaxed.linear_threshold, 0.2);
    }

    #[test]
    fn test_sleep_tracker_creation() {
        let tracker = SleepTracker::new(SleepConfig::default());
        assert_eq!(tracker.state, SleepState::Awake);
        assert_eq!(tracker.low_motion_time, 0.0);
    }

    #[test]
    fn test_sleep_tracker_low_motion() {
        let mut tracker = SleepTracker::new(SleepConfig::new(0.1, 0.1, 0.5));

        // 低速运动 0.3 秒（未达到阈值）
        let changed = tracker.update(XYZ::new(0.05, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0), 0.3);
        assert!(!changed);
        assert_eq!(tracker.state, SleepState::Awake);
        assert_eq!(tracker.low_motion_time, 0.3);

        // 继续低速运动 0.3 秒（达到阈值）
        let changed = tracker.update(XYZ::new(0.05, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0), 0.3);
        assert!(changed);
        assert_eq!(tracker.state, SleepState::Sleeping);
    }

    #[test]
    fn test_sleep_tracker_high_motion_reset() {
        let mut tracker = SleepTracker::new(SleepConfig::new(0.1, 0.1, 0.5));

        // 低速运动 0.3 秒
        tracker.update(XYZ::new(0.05, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0), 0.3);
        assert_eq!(tracker.low_motion_time, 0.3);

        // 高速运动（重置计时器）
        tracker.update(XYZ::new(0.5, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0), 0.1);
        assert_eq!(tracker.low_motion_time, 0.0);
        assert_eq!(tracker.state, SleepState::Awake);
    }

    #[test]
    fn test_sleep_tracker_wake() {
        let mut tracker = SleepTracker::new(SleepConfig::new(0.1, 0.1, 0.5));

        // 进入休眠
        tracker.update(XYZ::new(0.05, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0), 0.6);
        assert_eq!(tracker.state, SleepState::Sleeping);

        // 强制唤醒
        tracker.wake();
        assert_eq!(tracker.state, SleepState::Awake);
        assert_eq!(tracker.low_motion_time, 0.0);
    }

    #[test]
    fn test_sleep_tracker_force_sleep() {
        let mut tracker = SleepTracker::new(SleepConfig::default());
        assert_eq!(tracker.state, SleepState::Awake);

        tracker.sleep();
        assert_eq!(tracker.state, SleepState::Sleeping);
    }

    #[test]
    fn test_sleep_tracker_is_sleeping() {
        let mut tracker = SleepTracker::new(SleepConfig::default());
        assert!(!tracker.is_sleeping());
        assert!(tracker.is_awake());

        tracker.sleep();
        assert!(tracker.is_sleeping());
        assert!(!tracker.is_awake());
    }

    #[test]
    fn test_sleep_tracker_reset() {
        let mut tracker = SleepTracker::new(SleepConfig::default());

        tracker.update(XYZ::new(0.05, 0.0, 0.0), XYZ::new(0.0, 0.0, 0.0), 0.3);
        tracker.sleep();

        tracker.reset();
        assert_eq!(tracker.state, SleepState::Awake);
        assert_eq!(tracker.low_motion_time, 0.0);
    }

    #[test]
    fn test_sleep_tracker_angular_velocity() {
        let mut tracker = SleepTracker::new(SleepConfig::new(0.1, 0.1, 0.5));

        // 线速度低，但角速度高（不应进入休眠）
        tracker.update(XYZ::new(0.05, 0.0, 0.0), XYZ::new(0.5, 0.0, 0.0), 0.6);
        assert_eq!(tracker.state, SleepState::Awake);
        assert_eq!(tracker.low_motion_time, 0.0);

        // 线速度和角速度都低（应进入休眠）
        tracker.update(XYZ::new(0.05, 0.0, 0.0), XYZ::new(0.05, 0.0, 0.0), 0.6);
        assert_eq!(tracker.state, SleepState::Sleeping);
    }
}
