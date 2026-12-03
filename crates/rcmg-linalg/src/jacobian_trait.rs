//! 统一的雅可比矩阵 trait
//!
//! 为 RCMG 中不同用途的雅可比矩阵提供统一接口。

/// 雅可比矩阵通用 trait
///
/// 不同模块的雅可比矩阵有不同的用途和表示：
/// - `RobotJacobian`: 6×n 矩阵（机器人运动学）
/// - `ConstraintJacobian`: 1×12 向量（约束求解）
/// - `Jacobian3`: 3×3 矩阵（通用数值计算）
/// - `Jacobian6`: 6×6 矩阵（通用数值计算）
///
/// 此 trait 提供最小公共接口，用于：
/// - 类型识别和文档
/// - 基础维度查询
/// - 未来可能的通用算法
pub trait JacobianMatrix {
    /// 获取行数
    fn rows(&self) -> usize;

    /// 获取列数
    fn cols(&self) -> usize;

    /// 获取总元素数量
    fn size(&self) -> usize {
        self.rows() * self.cols()
    }

    /// 是否为方阵
    fn is_square(&self) -> bool {
        self.rows() == self.cols()
    }
}
