//! 索引拥有不可变线段，节点只缓存派生范围；没有宿主文档或重复几何模型。
use alloc::vec::Vec;
use rcmg_core::FloatScalar;
use rcmg_geometry::{Box2, Segment2};

/// 静态二维线段BVH的构建与退化策略，坐标m、平方长度m²。
#[derive(Debug, Clone, Copy)]
pub struct SegmentIndexOptions<T: FloatScalar = f32> {
    /// 每个叶最多存放的线段数，必须大于零。
    pub leaf_capacity: usize,
    /// 长度平方不超过该值的段按起点处理；默认0，调用方可显式选择旧合同。
    pub degenerate_length_squared: T,
}

impl<T: FloatScalar> Default for SegmentIndexOptions<T> {
    fn default() -> Self {
        Self {
            leaf_capacity: 8,
            degenerate_length_squared: T::ZERO,
        }
    }
}

/// 只读、拥有输入的二维线段距离索引；不提供隐式更新，几何变化须重建。
///
/// 支持f32/f64。构建允许空集及零长段；内部可重排图元，不承诺输入序号/命中身份。
/// 这不是包含/射线/重叠端口；最近距离由`NearestSegmentDistance2D`查询。
#[derive(Debug, Clone)]
pub struct SegmentIndex2<T: FloatScalar = f32> {
    pub(super) segments: Vec<Segment2<T>>,
    pub(super) nodes: Vec<Node<T>>,
    pub(super) root: Option<usize>,
    pub(super) options: SegmentIndexOptions<T>,
    /// 原根盒两个对角范数平方之和，保守覆盖全部端点；仅派生数值域证书。
    pub(super) coordinate_bound_squared: T,
}

#[derive(Debug, Clone)]
pub(super) struct Node<T: FloatScalar> {
    pub bounds: Box2<T>,
    pub kind: NodeKind,
}

#[derive(Debug, Clone, Copy)]
pub(super) enum NodeKind {
    Leaf { start: usize, len: usize },
    Branch { left: usize, right: usize },
}

/// 参数、输入、分配及算术失败均显式表达，不能与空集混淆。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SegmentIndexError {
    /// 叶容量必须大于零。
    InvalidLeafCapacity,
    /// 平方长度退化阈值必须有限且非负。
    InvalidDegeneracyThreshold,
    /// 指定输入段有非有限坐标，保留原输入序号。
    NonFiniteSegment(usize),
    /// 查询点不是有限二维坐标。
    NonFiniteQuery,
    /// 访问的度量中间值无法由所选标量表示。
    NumericRange,
    /// 节点计数或分配无法满足实际输入；不是固定内存余量门槛。
    Capacity,
}

impl core::fmt::Display for SegmentIndexError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidLeafCapacity => f.write_str("线段索引叶容量必须大于零"),
            Self::InvalidDegeneracyThreshold => f.write_str("线段退化平方长度必须有限且非负"),
            Self::NonFiniteSegment(index) => write!(f, "线段{index}含非有限坐标"),
            Self::NonFiniteQuery => f.write_str("线段距离查询点必须有限"),
            Self::NumericRange => f.write_str("线段距离计算超出所选标量的可表示范围"),
            Self::Capacity => f.write_str("线段索引节点计数或分配失败"),
        }
    }
}
impl core::error::Error for SegmentIndexError {}

// FloatScalar约定IEEE浮点；不把f64窄化到f32作分类。
pub(super) fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}
