//! 批切只消费明确给出的参数/顶点关联，不负责证明曲线相交。
use crate::{EdgeId, VertexId};
use alloc::vec::Vec;
use core::fmt;
use rcmg_core::XYZ;

/// 一个经过曲线求值确认的旧式单边分裂点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeSplitPoint {
    /// 三维边原生参数。
    pub parameter: f32,
    /// 参数对应的三维点。
    pub point: XYZ<f32>,
}

/// 边分裂后的稠密映射，不是持久作者身份继承证书。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeSplitResult {
    /// 按原边方向排列的子边，第一项保留原稠密边 ID。
    pub edges: Vec<EdgeId>,
    /// 有序内部切点；旧单边入口全部新建，批入口可以复用旧顶点。
    pub vertices: Vec<VertexId>,
}

/// 边分裂失败原因；保留旧单边错误类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeSplitError {
    /// 容差不是有限正数。
    InvalidTolerance,
    /// 边引用失效。
    InvalidEdge,
    /// 原边参数范围退化。
    DegenerateRange,
    /// 分裂点非法或不在参数开区间内。
    InvalidSplitPoint,
    /// 分裂参数重复或几何不可区分。
    DuplicateParameter,
    /// 原拓扑或重建拓扑无效。
    InvalidTopology,
}

impl fmt::Display for EdgeSplitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidTolerance => "边分裂容差必须是有限正数",
            Self::InvalidEdge => "边分裂引用了不存在的边",
            Self::DegenerateRange => "边分裂原生参数范围退化",
            Self::InvalidSplitPoint => "边分裂点非法或不位于参数开区间",
            Self::DuplicateParameter => "边分裂参数重复",
            Self::InvalidTopology => "边分裂前后拓扑引用无效",
        })
    }
}

/// 明确的切点身份；不按坐标或容差自动合并顶点。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeSplitVertex {
    /// 复用输入拓扑已有顶点；位置和容差均保持。
    Existing(VertexId),
    /// 引用本次 `new_points` 的槽，同槽在所有边共享一个新顶点。
    New(usize),
}

/// 原生参数和调用方已选定的共同顶点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EdgeSplitVertexPoint {
    /// 原生参数，必须严格位于原边开区间内。
    pub parameter: f32,
    /// 明确的顶点身份。
    pub vertex: EdgeSplitVertex,
}

/// 一条原边只出现一次，多个参数在同一请求中排序处理。
#[derive(Debug, Clone, Copy)]
pub struct EdgeSplitRequest<'a> {
    /// 输入拓扑中的稠密边 ID。
    pub edge: EdgeId,
    /// 无须预排序的内部切点。
    pub points: &'a [EdgeSplitVertexPoint],
}

/// 显式结构工作预算；不代替几何求交层的数值/时间预算。
#[derive(Debug, Clone, Copy)]
pub struct EdgeSplitBudget {
    /// 输入表项与关联总数上限，不包含曲线内部控制点字节。
    pub max_input_elements: usize,
    /// 请求边数上限。
    pub max_edges: usize,
    /// 全部内部切点出现次数上限。
    pub max_points: usize,
    /// 新顶点表长度上限。
    pub max_new_vertices: usize,
    /// 输出全部环边出现次数上限。
    pub max_loop_occurrences: usize,
    /// 输出参数曲线出现次数上限。
    pub max_pcurves: usize,
}

/// 一条原边对应的全部结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeSplitMapping {
    /// 原稠密边 ID。
    pub source: EdgeId,
    /// 参数顺序与全部子边。
    pub split: EdgeSplitResult,
}

/// 一个原子批切结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EdgeSplitBatchResult {
    /// 与请求顺序一致的原边映射。
    pub mappings: Vec<EdgeSplitMapping>,
    /// 与 `new_points` 槽一一对应的新顶点，不含复用旧点。
    pub new_vertices: Vec<VertexId>,
}

/// 批切失败；安全入口所有返回错误均保持原拓扑和值不变。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeSplitBatchError {
    /// 原单边准入错误。
    Input(EdgeSplitError),
    /// 同一原边重复请求。
    DuplicateEdge,
    /// 旧顶点或新点槽非法，或新点未被使用。
    InvalidVertex,
    /// 结构工作预算耗尽。
    BudgetExceeded,
    /// 计数或稠密 ID 溢出。
    CapacityOverflow,
    /// 可恢复的 Vec 预留失败；不承诺接管 Rust 全局 OOM abort。
    AllocationFailed,
    /// 点距区间与长度阈值相交，不能保守证明所需关系。
    UncertainDistance,
}

impl fmt::Display for EdgeSplitBatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input(error) => fmt::Display::fmt(error, f),
            Self::DuplicateEdge => f.write_str("批切重复引用同一原边"),
            Self::InvalidVertex => f.write_str("批切顶点或新点槽无效"),
            Self::BudgetExceeded => f.write_str("批切结构工作超出预算"),
            Self::CapacityOverflow => f.write_str("批切数量或稠密身份溢出"),
            Self::AllocationFailed => f.write_str("批切临时存储预留失败"),
            Self::UncertainDistance => f.write_str("批切点距与容差关系不能保守认证"),
        }
    }
}

impl From<EdgeSplitError> for EdgeSplitBatchError {
    fn from(error: EdgeSplitError) -> Self {
        Self::Input(error)
    }
}
