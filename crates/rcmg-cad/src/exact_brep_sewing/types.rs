//! 精确缝合输入、结果及来源DTO；不承载点边复制算法。
use super::BRepSewingInputMap;
use alloc::{string::String, vec::Vec};
use rcmg_topo::{BRepTopology, EdgeId, FaceId, ShellId};

/// 一组待缝合的来源面。
pub struct ExactBRepSewingInput<'a> {
    /// 来源输入的稳定名称。
    pub source_name: &'a str,
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: &'a BRepTopology,
    /// 参与操作的面引用。
    pub faces: Vec<FaceId>,
}

/// 精确缝合行为选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactBRepSewingOptions {
    /// 几何计算容差。
    pub tolerance: f32,
    /// 是否要求所有结果壳闭合。
    pub require_closed: bool,
    /// 是否为闭合壳创建实体。
    pub create_solids: bool,
}

impl Default for ExactBRepSewingOptions {
    fn default() -> Self {
        Self {
            tolerance: 1.0e-5,
            require_closed: false,
            create_solids: true,
        }
    }
}

/// 缝合结果中的稳定拓扑元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BRepSewingElement {
    #[doc = "边子形状或结果元素。"]
    Edge(EdgeId),
    #[doc = "面子形状或结果元素。"]
    Face(FaceId),
    #[doc = "壳子形状、抽壳特征或结果元素。"]
    Shell(ShellId),
    #[doc = "实体子形状或结果元素。"]
    Solid(usize),
}

/// 缝合前后稳定来源关系。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepSewingProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: BRepSewingElement,
}

/// 一个连通缝合壳的状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepSewnShell {
    /// 结果壳的标识符。
    pub shell: ShellId,
    /// 壳是否闭合。
    pub closed: bool,
    /// 结果实体的索引。
    pub solid: Option<usize>,
    /// 面数量。
    pub face_count: usize,
    /// 边界边数量。
    pub boundary_edge_count: usize,
}

/// 精确缝合输出。
#[derive(Debug, Clone)]
pub struct ExactBRepSewingResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 缝合得到的壳摘要。
    pub shells: Vec<BRepSewnShell>,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<BRepSewingProvenance>,
    /// 按原inputs顺序给出完整typed复制/共享来源证书；不需解析provenance名称。
    pub input_maps: Vec<BRepSewingInputMap>,
}

/// 不可定向壳中的一条面邻接奇偶约束。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepOrientationConflictStep {
    /// 共享边。
    pub edge: usize,
    /// 路径中的第一张面。
    pub first_face: usize,
    /// 路径中的第二张面。
    pub second_face: usize,
    /// 两个边使用方向相同，因此相邻面必须具有不同翻转状态。
    pub requires_flip: bool,
    /// 第一张面组合面方向后的有效边方向。
    pub first_forward: bool,
    /// 第二张面组合面方向后的有效边方向。
    pub second_forward: bool,
    /// 共享边起点的调试坐标，用于在 UI/CLI 中定位冲突几何。
    pub edge_anchor: String,
}

/// 非流形边上的一个有向面使用。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BRepNonManifoldEdgeUse {
    /// 缝合结果中的面。
    pub face: usize,
    /// 输入面对应的稳定来源名。
    pub source_name: String,
    /// 组合面方向后的有效边方向。
    pub forward: bool,
}

/// 开放壳边界的有界诊断记录。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BRepOpenBoundaryEdge {
    /// 缝合候选拓扑中的边 ID。
    pub edge: usize,
    /// 唯一使用该边的面 ID。
    pub face: usize,
    /// 起点三维坐标的 IEEE 754 位模式。
    pub start_bits: [u32; 3],
    /// 终点三维坐标的 IEEE 754 位模式。
    pub end_bits: [u32; 3],
}
