//! 精确交线在 arrangement 前后的稳定曲线与父边身份。

/// 一条几何连续交线 strand 的稳定身份。
///
/// arrangement 将权威边切成多个半边时，所有半边继承同一 strand；该身份只
/// 描述连续关系，不承担用户可见名称或拓扑边索引职责。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IntersectionStrandId(pub usize);

/// arrangement 之前权威交线边的稳定父身份。
///
/// 该类型与当前图中的 `IntersectionEdgeId` 分离，因为父边在细分图中可以不再
/// 作为实体边存在。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct IntersectionParentEdgeId(pub usize);
