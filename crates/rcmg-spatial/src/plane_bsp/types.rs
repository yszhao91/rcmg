use alloc::vec::Vec;
use core::fmt;
use rcmg_core::FloatScalar;
use rcmg_geometry::Plane;

/// primitive 相对分割平面的关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaneRelation {
    Front,
    Back,
    Coplanar,
    Spanning,
}

/// primitive 被平面切分后的片段。
#[derive(Debug, Clone)]
pub struct PlaneSplit<P> {
    pub front: Vec<P>,
    pub back: Vec<P>,
}

impl<P> PlaneSplit<P> {
    pub const fn new(front: Vec<P>, back: Vec<P>) -> Self {
        Self { front, back }
    }
}

/// 平面 BSP primitive 契约。
///
/// 提供者负责有限单位法向和与原几何一致的支撑点，容差使用模型长度单位。
/// 三个入口均须传播非法输入与数值失败，不得将失败发布为共面、空片或替代平面。
pub trait PlanePartitionPrimitive<T: FloatScalar>: Clone {
    fn partition_plane(&self) -> Result<Plane<T>, PlaneBspBuildError>;
    fn classify_against(
        &self,
        plane: &Plane<T>,
        tolerance: T,
    ) -> Result<PlaneRelation, PlaneBspBuildError>;
    fn split_by_plane(
        &self,
        plane: &Plane<T>,
        tolerance: T,
    ) -> Result<PlaneSplit<Self>, PlaneBspBuildError>;
}

/// BSP 构建配置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaneBspOptions<T: FloatScalar> {
    pub tolerance: T,
    pub max_depth: usize,
    pub max_nodes: usize,
}

impl<T: FloatScalar> PlaneBspOptions<T> {
    pub(crate) fn validate(self) -> Result<Self, PlaneBspBuildError> {
        if !finite(self.tolerance)
            || self.tolerance <= T::ZERO
            || self.max_depth == 0
            || self.max_nodes == 0
        {
            Err(PlaneBspBuildError::InvalidOptions)
        } else {
            Ok(self)
        }
    }
}

impl<T: FloatScalar> Default for PlaneBspOptions<T> {
    fn default() -> Self {
        Self {
            tolerance: T::from_f32(1.0e-6),
            max_depth: 128,
            max_nodes: 1_000_000,
        }
    }
}

/// BSP 构建报告。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PlaneBspBuildReport {
    pub input_primitives: usize,
    pub output_fragments: usize,
    pub node_count: usize,
    pub maximum_depth: usize,
    pub split_count: usize,
}

/// 原BSP构建、分类及切分共用错误；数值失败不能解释为空树或共面。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlaneBspBuildError {
    InvalidOptions,
    DepthBudgetExceeded,
    NodeBudgetExceeded,
    UnproductiveSplit,
    /// 原输入非有限或退化，不能提供分割平面。
    InvalidPrimitive,
    /// 有限输入的中间结果或输出不能可靠表示。
    NumericalFailure,
}

impl fmt::Display for PlaneBspBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidOptions => "平面 BSP 配置无效",
            Self::DepthBudgetExceeded => "平面 BSP 深度超过预算",
            Self::NodeBudgetExceeded => "平面 BSP 节点数量超过预算",
            Self::UnproductiveSplit => "primitive 跨越平面但未产生有效切分片段",
            Self::InvalidPrimitive => "平面BSP输入非有限或退化",
            Self::NumericalFailure => "平面BSP数值计算或输出表示失败",
        })
    }
}

pub(crate) fn finite<T: FloatScalar>(value: T) -> bool {
    value.abs() < T::ONE / T::ZERO
}

pub(crate) fn validate_plane<T: FloatScalar>(plane: &Plane<T>) -> Result<(), PlaneBspBuildError> {
    let n = plane.normal;
    if ![
        plane.origin.x,
        plane.origin.y,
        plane.origin.z,
        n.x,
        n.y,
        n.z,
    ]
    .into_iter()
    .all(finite)
        || n == rcmg_core::XYZ::ZERO
    {
        return Err(PlaneBspBuildError::InvalidPrimitive);
    }
    Ok(())
}
