//! 配准的规范选项、原生精度结果与真实终止；无作者或设备类型。
use rcmg_core::{FloatScalar, Mat4};

/// 局部点到点ICP；所有位置、距离与RMS使用m。
#[derive(Clone, Copy, Debug)]
pub struct ICPOptions<T = f32> {
    /// 最多更新次数，必须大于0；耗尽仍返回有限候选和IterationLimit。
    pub maximum_iterations: usize,
    /// 返回矩阵的RMS阈值（m），有限且大于0。
    pub tolerance_m: T,
    /// None先对齐质心；Some严格使用提供的正向刚体初值，不偷偷再居中。
    pub initial_transform: Option<Mat4<T>>,
    /// 可选闭对应距离（m）；None不过滤，Some必须有限且非负。
    pub maximum_correspondence_distance_m: Option<T>,
    /// 单侧点数上限；在工作副本分配前检查，不是字节或CPU预算。
    pub maximum_points: usize,
}
impl<T: FloatScalar> Default for ICPOptions<T> {
    fn default() -> Self {
        Self {
            maximum_iterations: 50,
            tolerance_m: T::from_f64(1e-6),
            initial_transform: None,
            maximum_correspondence_distance_m: None,
            maximum_points: 1_000_000,
        }
    }
}

/// 源点到目标坐标的正向刚体候选；T由原生来源精度决定。
#[derive(Clone, Debug)]
pub struct ICPResult<T = f32> {
    /// 实际公开的原类型矩阵，不拿内部f64替代误差测量。
    pub transform: Mat4<T>,
    /// 该矩阵下保留对应的最近距离RMS（m）。
    pub error: T,
    /// 已尝试的更新次数。
    pub iterations: usize,
}
/// 局部终止；不证明全局匹配或物理身份。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ICPTermination {
    /// 公开矩阵的RMS已满足米制阈值。
    Converged,
    /// 更新额度耗尽，不能当作成功对齐。
    IterationLimit,
    /// 残差不再改善，但尚未满足RMS阈值；保留最佳候选。
    Stationary,
}
/// 配准的候选、覆盖率与终止。
#[derive(Clone, Debug)]
pub struct ICPReport<T = f32> {
    /// 实际候选与原精度误差。
    pub result: ICPResult<T>,
    /// 为什么停止；Stationary不是Converged。
    pub termination: ICPTermination,
    /// 最终候选保留的对应数量。
    pub matched_points: usize,
    /// 源点数；对应比例必须与RMS一起解释。
    pub source_points: usize,
}
