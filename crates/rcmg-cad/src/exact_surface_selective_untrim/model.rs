//! 选择性反裁剪的公共契约。

use alloc::vec::Vec;

use rcmg_topo::{EdgeId, FaceId, LoopId, VertexId};

/// 一个面上需要移除的稳定内部裁剪环集合。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceInnerTrimSelection {
    /// 来源面。
    pub face: FaceId,
    /// 要移除的内环；空集合表示仅复制该面。
    pub removed_inner_loops: Vec<LoopId>,
}

/// 选择性反裁剪失败类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSelectiveUntrimError {
    /// 来源名、拓扑或选择集合无效。
    InvalidInput,
    /// 没有选择任何内环。
    NoLoopSelected,
    /// 面选择重复。
    DuplicateFace(FaceId),
    /// 内环选择重复。
    DuplicateLoop(LoopId),
    /// 来源面不存在。
    MissingFace(FaceId),
    /// 来源环不存在。
    MissingLoop(LoopId),
    /// 环不属于声明的面或不是内环。
    LoopOutsideFace {
        /// 声明拥有该环的面。
        face: FaceId,
        /// 不属于声明面的环。
        loop_id: LoopId,
    },
    /// 来源边不存在。
    MissingEdge(EdgeId),
    /// 来源顶点不存在。
    MissingVertex(VertexId),
    /// 来源环缺少 p-curve。
    MissingPCurve {
        /// 缺少参数曲线的所属面。
        face: FaceId,
        /// 缺少参数曲线的环。
        loop_id: LoopId,
    },
    /// 结果拓扑无效。
    InvalidResult,
}

impl core::fmt::Display for ExactSelectiveUntrimError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("选择性反裁剪输入无效"),
            Self::NoLoopSelected => formatter.write_str("选择性反裁剪没有选择内环"),
            Self::DuplicateFace(face) => write!(formatter, "反裁剪面重复: {}", face.0),
            Self::DuplicateLoop(loop_id) => write!(formatter, "反裁剪内环重复: {}", loop_id.0),
            Self::MissingFace(face) => write!(formatter, "反裁剪面不存在: {}", face.0),
            Self::MissingLoop(loop_id) => write!(formatter, "反裁剪环不存在: {}", loop_id.0),
            Self::LoopOutsideFace { face, loop_id } => {
                write!(formatter, "环 {} 不是面 {} 的内环", loop_id.0, face.0)
            }
            Self::MissingEdge(edge) => write!(formatter, "反裁剪边不存在: {}", edge.0),
            Self::MissingVertex(vertex) => write!(formatter, "反裁剪顶点不存在: {}", vertex.0),
            Self::MissingPCurve { face, loop_id } => {
                write!(formatter, "面 {} 的环 {} 缺少 p-curve", face.0, loop_id.0)
            }
            Self::InvalidResult => formatter.write_str("选择性反裁剪结果无效"),
        }
    }
}
