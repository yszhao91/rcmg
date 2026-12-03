//! 控制模块
//!
//! 提供 PID、纯跟踪和 Stanley；LqrController 当前为比例反馈，没有 MPC。

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// PID 控制器
#[derive(Debug, Clone)]
pub struct PidController {
    /// 比例增益
    pub kp: f64,
    /// 积分增益
    pub ki: f64,
    /// 微分增益
    pub kd: f64,
    /// 积分累积
    integral: f64,
    /// 上一次误差
    prev_error: f64,
    /// 积分限幅
    pub integral_limit: f64,
}

impl PidController {
    /// 创建新的 PID 控制器
    pub fn new(kp: f64, ki: f64, kd: f64) -> Self {
        Self {
            kp,
            ki,
            kd,
            integral: 0.0,
            prev_error: 0.0,
            integral_limit: 100.0,
        }
    }

    /// 设置积分限幅
    pub fn set_integral_limit(&mut self, limit: f64) {
        self.integral_limit = limit;
    }

    /// 计算控制输出
    ///
    /// # 参数
    /// - `setpoint`: 目标值
    /// - `measurement`: 测量值
    /// - `dt`: 时间步长
    pub fn compute(&mut self, setpoint: f64, measurement: f64, dt: f64) -> f64 {
        let error = setpoint - measurement;

        // 比例项
        let p_term = self.kp * error;

        // 积分项
        self.integral += error * dt;
        self.integral = self
            .integral
            .clamp(-self.integral_limit, self.integral_limit);
        let i_term = self.ki * self.integral;

        // 微分项
        let derivative = if dt > 0.0 {
            (error - self.prev_error) / dt
        } else {
            0.0
        };
        let d_term = self.kd * derivative;

        self.prev_error = error;

        p_term + i_term + d_term
    }

    /// 重置控制器状态
    pub fn reset(&mut self) {
        self.integral = 0.0;
        self.prev_error = 0.0;
    }
}

/// 车辆状态
#[derive(Debug, Clone, Copy)]
pub struct VehicleState {
    /// 位置
    pub position: XYZ<f64>,
    /// 速度
    pub velocity: XYZ<f64>,
    /// 航向角（弧度）
    pub yaw: f64,
    /// 角速度（弧度/秒）
    pub yaw_rate: f64,
}

impl VehicleState {
    /// 创建新的车辆状态
    pub fn new(position: XYZ<f64>, velocity: XYZ<f64>, yaw: f64, yaw_rate: f64) -> Self {
        Self {
            position,
            velocity,
            yaw,
            yaw_rate,
        }
    }

    /// 创建零状态
    pub fn zero() -> Self {
        Self {
            position: XYZ::new(0.0, 0.0, 0.0),
            velocity: XYZ::new(0.0, 0.0, 0.0),
            yaw: 0.0,
            yaw_rate: 0.0,
        }
    }
}

/// 控制指令
#[derive(Debug, Clone, Copy)]
pub struct ControlCommand {
    /// 加速度（m/s²）
    pub acceleration: f64,
    /// 转向角（弧度）
    pub steering_angle: f64,
}

impl ControlCommand {
    /// 创建新的控制指令
    pub fn new(acceleration: f64, steering_angle: f64) -> Self {
        Self {
            acceleration,
            steering_angle,
        }
    }

    /// 创建零指令
    pub fn zero() -> Self {
        Self {
            acceleration: 0.0,
            steering_angle: 0.0,
        }
    }
}

/// 纯跟踪控制器（Pure Pursuit）
pub struct PurePursuitController {
    /// 前视距离
    pub lookahead_distance: f64,
    /// 车辆轴距
    pub wheelbase: f64,
}

impl PurePursuitController {
    /// 创建新的纯跟踪控制器
    pub fn new(lookahead_distance: f64, wheelbase: f64) -> Self {
        Self {
            lookahead_distance,
            wheelbase,
        }
    }

    /// 计算转向角
    ///
    /// # 参数
    /// - `current_state`: 当前车辆状态
    /// - `target_point`: 目标点
    pub fn compute_steering(&self, current_state: &VehicleState, target_point: &XYZ<f64>) -> f64 {
        // 计算目标点在车辆坐标系中的位置
        let dx = target_point.x - current_state.position.x;
        let dy = target_point.y - current_state.position.y;

        let cos_yaw = current_state.yaw.cos();
        let sin_yaw = current_state.yaw.sin();

        let _local_x = dx * cos_yaw + dy * sin_yaw;
        let local_y = -dx * sin_yaw + dy * cos_yaw;

        // 计算曲率
        let curvature = 2.0 * local_y / (self.lookahead_distance * self.lookahead_distance);

        // 计算转向角
        (self.wheelbase * curvature).atan()
    }
}

/// 斯坦利控制器（Stanley Controller）
pub struct StanleyController {
    /// 增益系数
    pub k: f64,
    /// 车辆轴距
    pub wheelbase: f64,
}

impl StanleyController {
    /// 创建新的斯坦利控制器
    pub fn new(k: f64, wheelbase: f64) -> Self {
        Self { k, wheelbase }
    }

    /// 计算转向角
    ///
    /// # 参数
    /// - `current_state`: 当前车辆状态
    /// - `path_yaw`: 路径航向角
    /// - `cross_track_error`: 横向误差
    pub fn compute_steering(
        &self,
        current_state: &VehicleState,
        path_yaw: f64,
        cross_track_error: f64,
    ) -> f64 {
        // 航向误差
        let heading_error = path_yaw - current_state.yaw;

        // 横向误差项
        let velocity = (current_state.velocity.x * current_state.velocity.x
            + current_state.velocity.y * current_state.velocity.y)
            .sqrt();
        let cross_track_term = (self.k * cross_track_error / (velocity + 0.1)).atan();

        heading_error + cross_track_term
    }
}

/// 保留 LQR 名称的比例反馈配置；当前没有 Riccati 方程/最优增益求解。
pub struct LqrController {
    /// 状态权重矩阵（对角元素）
    pub q: Vec<f64>,
    /// 控制权重矩阵（对角元素）
    pub r: Vec<f64>,
}

impl LqrController {
    /// 创建新的 LQR 控制器
    pub fn new(q: Vec<f64>, r: Vec<f64>) -> Self {
        Self { q, r }
    }

    /// 按 q/r 构造逐分量比例增益并返回负反馈，不求解 LQR。
    pub fn compute(&self, state_error: &[f64]) -> Vec<f64> {
        // 简化实现：比例控制
        let mut control = Vec::new();
        for (i, &error) in state_error.iter().enumerate() {
            let gain = if i < self.q.len() && i < self.r.len() {
                self.q[i] / (self.r[i] + 1.0)
            } else {
                1.0
            };
            control.push(-gain * error);
        }
        control
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pid_controller_creation() {
        let pid = PidController::new(1.0, 0.1, 0.01);
        assert!((pid.kp - 1.0).abs() < 1e-10);
        assert!((pid.ki - 0.1).abs() < 1e-10);
        assert!((pid.kd - 0.01).abs() < 1e-10);
    }

    #[test]
    fn test_pid_proportional() {
        let mut pid = PidController::new(1.0, 0.0, 0.0);
        let output = pid.compute(10.0, 5.0, 0.1);
        assert!((output - 5.0).abs() < 1e-10); // P = 1.0 * (10 - 5) = 5
    }

    #[test]
    fn test_pid_reset() {
        let mut pid = PidController::new(1.0, 0.1, 0.01);
        pid.compute(10.0, 5.0, 0.1);
        pid.reset();
        assert!((pid.integral).abs() < 1e-10);
        assert!((pid.prev_error).abs() < 1e-10);
    }

    #[test]
    fn test_vehicle_state_creation() {
        let state = VehicleState::new(XYZ::new(1.0, 2.0, 0.0), XYZ::new(5.0, 0.0, 0.0), 0.5, 0.1);
        assert!((state.position.x - 1.0).abs() < 1e-10);
        assert!((state.yaw - 0.5).abs() < 1e-10);
    }

    #[test]
    fn test_vehicle_state_zero() {
        let state = VehicleState::zero();
        assert!((state.position.x).abs() < 1e-10);
        assert!((state.velocity.x).abs() < 1e-10);
        assert!((state.yaw).abs() < 1e-10);
    }

    #[test]
    fn test_control_command() {
        let cmd = ControlCommand::new(2.0, 0.1);
        assert!((cmd.acceleration - 2.0).abs() < 1e-10);
        assert!((cmd.steering_angle - 0.1).abs() < 1e-10);
    }

    #[test]
    fn test_pure_pursuit_controller() {
        let controller = PurePursuitController::new(5.0, 2.5);
        let state = VehicleState::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(10.0, 0.0, 0.0), 0.0, 0.0);
        let target = XYZ::new(5.0, 1.0, 0.0);

        let steering = controller.compute_steering(&state, &target);
        assert!(steering.abs() < 1.0); // 应该是一个合理的转向角
    }

    #[test]
    fn test_stanley_controller() {
        let controller = StanleyController::new(1.0, 2.5);
        let state = VehicleState::new(XYZ::new(0.0, 0.0, 0.0), XYZ::new(10.0, 0.0, 0.0), 0.0, 0.0);

        let steering = controller.compute_steering(&state, 0.1, 0.5);
        assert!(steering.abs() < 1.0);
    }

    #[test]
    fn test_lqr_controller() {
        let controller = LqrController::new(vec![1.0, 1.0], vec![0.1, 0.1]);
        let state_error = vec![1.0, 0.5];
        let control = controller.compute(&state_error);

        assert_eq!(control.len(), 2);
        assert!(control[0] < 0.0); // 应该是负反馈
    }
}
