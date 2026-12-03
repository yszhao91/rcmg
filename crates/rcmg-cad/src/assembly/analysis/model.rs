//! 装配分析与可视化结果模型。

use alloc::vec::Vec;
use rcmg_core::XYZ;

use crate::assembly::ComponentId;
/// 爆炸图
#[derive(Debug, Clone)]
pub struct ExplodedView {
    /// 爆炸步骤
    pub steps: Vec<ExplodeStep>,
}

/// 爆炸步骤
#[derive(Debug, Clone)]
pub struct ExplodeStep {
    /// 组件ID
    pub component: ComponentId,
    /// 爆炸方向
    pub direction: XYZ<f32>,
    /// 爆炸距离
    pub distance: f32,
}

/// 质量属性
#[derive(Debug, Clone)]
pub struct MassProperties {
    /// 总质量
    pub total_mass: f32,
    /// 质心
    pub center_of_mass: XYZ<f32>,
    /// 惯性矩阵
    pub inertia_tensor: [f32; 9],
}

