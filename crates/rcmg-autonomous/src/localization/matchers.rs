//! 领域配置到通用配准 Owner 的最小适配；没有第二套对应搜索或优化循环。
use super::Pose;
use rcmg_algo::pointcloud::{
    PointCloudError,
    icp::{ICPOptions, ICPReport, IcpTarget, icp},
    ndt::{NdtOptions, NdtReport, NdtTarget, ndt},
};
use rcmg_core::XYZ;

/// 定位用ICP配置；统计及状态直接返回原Algo合同。
pub struct IcpMatcher {
    /// 最大刚体更新次数，严格大于零。
    pub max_iterations: usize,
    /// 对应点RMS容差，m。
    pub convergence_threshold: f64,
    /// 闭对应距离门限，m，有限且非负。
    pub max_correspondence_distance: f64,
}
impl IcpMatcher {
    /// 保存配置；真实调用统一检查合法性。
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
    /// 使用已准备目标和调用者真实初值求解，不再原样返回initial_guess冒充配准。
    pub fn align(
        &self,
        source: &[XYZ<f64>],
        target: &IcpTarget,
        initial_guess: Pose,
    ) -> Result<ICPReport<f64>, PointCloudError> {
        icp(
            source,
            target,
            ICPOptions {
                maximum_iterations: self.max_iterations,
                tolerance_m: self.convergence_threshold,
                initial_transform: Some(initial_guess.to_matrix()?),
                maximum_correspondence_distance_m: Some(self.max_correspondence_distance),
                ..Default::default()
            },
        )
    }
}

/// 定位用NDT配置；模型准备和高斯评分属于原Algo Owner，不另设假评分。
#[derive(Default)]
pub struct NdtMatcher {
    /// 原求解选项；目标体素尺寸由已准备NdtTarget持有。
    pub options: NdtOptions,
}
impl NdtMatcher {
    /// 显式采用原Algo选项，不创建同义配置模型。
    pub fn new(options: NdtOptions) -> Self {
        Self { options }
    }
    /// 使用真实统计模型和LM求解；返回的驻点/预算状态不代表全局正确配准。
    pub fn align(
        &self,
        source: &[XYZ<f64>],
        target: &NdtTarget,
        initial_guess: Pose,
    ) -> Result<NdtReport, PointCloudError> {
        ndt(
            source,
            target,
            NdtOptions {
                initial_transform: initial_guess.to_matrix()?,
                ..self.options
            },
        )
    }
}
