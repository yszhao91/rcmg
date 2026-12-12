//! Tensor的唯一规范数据；公开访问仍为crate::Tensor和crate::Shape。
use alloc::vec::Vec;

/// 张量形状
pub type Shape = Vec<usize>;

/// 张量数据结构
#[derive(Debug, Clone)]
pub struct Tensor {
    /// 数据（一维数组）
    pub data: Vec<f32>,
    /// 形状（各维度大小）
    pub shape: Shape,
    /// 步幅（用于索引计算）
    pub strides: Vec<usize>,
}
