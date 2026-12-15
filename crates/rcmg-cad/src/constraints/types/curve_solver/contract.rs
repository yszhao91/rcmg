//! CAD特有的求解尺度与变量布局策略；不重导出曲线数据。
use alloc::vec::Vec;

/// 原CAD f32优化状态合同；不是通用曲线的数学合法域。
///
/// 基础布局不包含法向和权重。区域求解时仅为显式绑定关系追加变量。切片长度须为dof_count，
/// 回写只修改原变量位置；宿主负责事务/取消与原作者的发布。
pub trait CurveSolverState {
    /// 检查原求解尺度（m）与数学结构前置条件。
    fn is_solver_valid(&self) -> bool;
    /// 返回原变量数量和顺序对应的长度。
    fn dof_count(&self) -> usize;
    /// 按原变量顺序复制优化快照；O(自由度)。
    fn to_params(&self) -> Vec<f32>;
    /// 原地回写优化变量；切片长度由求解装配先验保证。
    fn apply_solver_params(&mut self, values: &[f32]);
}
