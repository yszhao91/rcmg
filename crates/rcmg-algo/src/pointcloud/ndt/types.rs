//! NDT 数据、单位、预算与原求解器诊断合同。
use rcmg_core::{Mat3, Mat4, XYZ};
use rcmg_optim::LeastSquaresResult;

/// 不可变目标模型的准备策略；所有长度用 m。
#[derive(Debug, Clone, Copy)]
pub struct NdtTargetOptions {
    /// 立方格边长，m，有限且严格大于零。
    pub resolution_m: f64,
    /// 每格用于估计分布的最少采样数，至少三个。
    pub minimum_points_per_cell: usize,
    /// 特征值下界相对于最大特征值的比例，位于 (0,1]；稳定平面采样。
    pub covariance_floor_ratio: f64,
    /// 输入点上限，在复制前检查。
    pub maximum_points: usize,
    /// 输入占用格上限，包括之后因采样不足而丢弃的格。
    pub maximum_cells: usize,
}
impl Default for NdtTargetOptions {
    fn default() -> Self {
        Self {
            resolution_m: 1.,
            minimum_points_per_cell: 6,
            covariance_floor_ratio: 0.01,
            maximum_points: 1_000_000,
            maximum_cells: 100_000,
        }
    }
}

/// 一格的公开诊断；协方差是特征值下界处理后的工作模型，不是作者原始样本矩阵。
#[derive(Debug, Clone)]
pub struct NdtCell {
    /// 相对于目标最小坐标原点的整数格索引。
    pub key: [i64; 3],
    /// 分布均值，m。
    pub mean_m: XYZ<f64>,
    /// 对称正定工作协方差，m²。
    pub covariance_m2: Mat3<f64>,
    /// 本格原始点数。
    pub sample_count: usize,
}

/// 一次局部 NDT 求解的有限工作预算。
#[derive(Debug, Clone, Copy)]
pub struct NdtOptions {
    /// 从来源坐标系到目标坐标系的正向刚体初值；严格采用，不隐式对齐质心。
    pub initial_transform: Mat4<f64>,
    /// 最大 LM 迭代次数，严格大于零。
    pub maximum_iterations: usize,
    /// 平移步长收敛尺度，m，严格大于零。
    pub translation_tolerance_m: f64,
    /// 旋转步长收敛尺度，rad，严格大于零。
    pub rotation_tolerance_rad: f64,
    /// 无量纲梯度容差，非负。
    pub gradient_tolerance: f64,
    /// 无量纲代价变化容差，非负。
    pub cost_tolerance: f64,
    /// 归一化平移及欧拉增量组合的单步二范数上限，严格大于零。
    pub maximum_normalized_step: f64,
    /// PCL 高斯形状参数使用的离群比例，严格位于 (0,1)。
    pub outlier_ratio: f64,
    /// 来源点数上限，在工作坐标复制前检查。
    pub maximum_points: usize,
}
impl Default for NdtOptions {
    fn default() -> Self {
        Self {
            initial_transform: Mat4::identity(),
            maximum_iterations: 80,
            translation_tolerance_m: 1e-6,
            rotation_tolerance_rad: 1e-6,
            gradient_tolerance: 1e-9,
            cost_tolerance: 1e-12,
            maximum_normalized_step: 1.,
            outlier_ratio: 0.55,
            maximum_points: 1_000_000,
        }
    }
}

/// 模型得分，不是点到点距离或配准正确性的证明。
#[derive(Debug, Clone, Copy)]
pub struct NdtScore {
    /// 每来源点 27 邻格的高斯响应之和的均值，范围 `[0,27]`，越大越好。
    pub mean_response: f64,
    /// 邻格内至少存在一个有效分布的来源点数；不等于内点认证。
    pub matched_points: usize,
    /// 所有来源点均进入代价，未覆盖的点不被丢弃。
    pub source_points: usize,
}

/// 实际变换、覆盖和原 Optim 停止原因；驻点不等于已恢复真实姿态。
#[derive(Debug, Clone)]
pub struct NdtReport {
    /// 从原始来源点到目标点的最终刚体矩阵。
    pub transform: Mat4<f64>,
    /// 公开矩阵重新求值的目标统计模型得分。
    pub score: NdtScore,
    /// 原 LM 结果；parameters 是体素归一化平移和 XYZ 欧拉增量 rad。
    /// cost = 0.5 * Σ(27-response)，没有删除无重叠来源点。
    pub optimization: LeastSquaresResult,
}
