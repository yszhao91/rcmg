//! 布尔面片抽取错误与具体诊断。
use super::*;
use core::fmt;
/// 非流形结果边上的一个布尔面片使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NonManifoldFragmentUse {
    /// 严格抽取后的临时面。
    pub temporary_face: FaceId,
    /// 焊接前拓扑中的来源面。
    pub source_face: FaceId,
    /// 来源面的布尔选择决策。
    pub decision: BooleanFragmentDecision,
    /// 来源面的曲面几何类型快照。
    pub surface: alloc::string::String,
    /// 来源面自身的拓扑方向。
    pub face_orientation: FaceOrientation,
    /// 按环方向排列的外边界顶点快照。
    pub outer_boundary: Vec<alloc::string::String>,
    /// 组合面方向后的有效边方向。
    pub forward: bool,
}

/// 布尔面片闭壳重建错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FragmentRebuildError {
    /// 来源拓扑自身不一致。
    InvalidSourceTopology,
    /// 选择引用了不存在的面。
    InvalidFace(FaceId),
    /// 同一来源面存在多个选择决定。
    DuplicateFace(FaceId),
    /// 没有任何应保留的面片。
    EmptyResult,
    /// 面片缺少精确参数曲线关联。
    MissingPCurve {
        /// 来源面。
        face_id: FaceId,
        /// 来源环。
        loop_id: LoopId,
        /// 环中的边出现索引。
        edge_index: usize,
    },
    /// 非退化边没有被恰好两张结果面使用。
    OpenOrNonManifoldEdge(EdgeId),
    /// 相邻结果面以相同方向使用共享边。
    InconsistentEdgeOrientation(EdgeId),
    /// 重建后的拓扑未通过一致性检查。
    InvalidResultTopology,
    /// 严格拓扑抽取后需要几何缝合，但缝合未形成闭壳。
    Sewing(ExactBRepSewingError),
    /// 几何缝合发现三张或更多被保留面共享同一边。
    NonManifoldSelection {
        /// 缝合结果中的非流形边。
        edge: usize,
        /// 可反投影到原布尔决策的全部使用。
        uses: Vec<NonManifoldFragmentUse>,
    },
    /// 被保留片段的共享边方向约束形成奇数翻转闭环。
    NonOrientableSelection {
        /// 触发冲突的缝合边。
        edge: usize,
        /// 已反投影到布尔来源面和分类决策的冲突闭环。
        cycle: Vec<NonOrientableFragmentStep>,
    },
}

impl fmt::Display for FragmentRebuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidSourceTopology => formatter.write_str("布尔面片来源拓扑不一致"),
            Self::InvalidFace(face_id) => {
                write!(formatter, "布尔选择引用了不存在的面 {:?}", face_id)
            }
            Self::DuplicateFace(face_id) => write!(formatter, "布尔选择重复指定面 {:?}", face_id),
            Self::EmptyResult => formatter.write_str("布尔面片选择没有产生任何结果边界"),
            Self::MissingPCurve {
                face_id,
                loop_id,
                edge_index,
            } => write!(
                formatter,
                "面 {:?} 的环 {:?} 第 {edge_index} 条边缺少 p-curve",
                face_id, loop_id
            ),
            Self::OpenOrNonManifoldEdge(edge_id) => {
                write!(formatter, "结果边 {:?} 不是闭合二流形边", edge_id)
            }
            Self::InconsistentEdgeOrientation(edge_id) => {
                write!(formatter, "结果边 {:?} 的相邻面方向不一致", edge_id)
            }
            Self::InvalidResultTopology => formatter.write_str("布尔面片重建结果拓扑不一致"),
            Self::Sewing(error) => write!(formatter, "布尔面片几何缝合失败: {error}"),
            Self::NonManifoldSelection { edge, uses } => write!(
                formatter,
                "布尔面片选择在缝合边 EdgeId({edge}) 形成非流形使用: {uses:?}"
            ),
            Self::NonOrientableSelection { edge, cycle } => write!(
                formatter,
                "布尔面片选择在缝合边 EdgeId({edge}) 形成不可定向闭环: {cycle:?}"
            ),
        }
    }
}
