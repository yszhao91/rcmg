//! 排列输出DTO及空构造；无构图、连接或来源解释算法。
use super::super::{diagnostic::PlanarDiagnostic, sources::PlanarSourceSpan};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
/// 焊接后的排列节点。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarNode {
    /// 由容差网格生成的确定性节点 ID。
    pub id: String,
    /// 二维位置。
    pub point: [f32; 2],
    /// 从该节点出发并按极角排序的半边索引。
    pub outgoing: Vec<usize>,
}

/// 平面拓扑元素的二维轴对齐范围。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct PlanarBounds2D {
    /// 最小坐标。
    pub minimum: [f32; 2],
    /// 最大坐标。
    pub maximum: [f32; 2],
}

/// 保留来源曲线参数区间的有向半边。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarHalfEdge<I> {
    /// 确定性半边 ID。
    pub id: String,
    /// 起点节点索引。
    pub origin: usize,
    /// 终点节点索引。
    pub target: usize,
    /// 反向半边索引。
    pub twin: usize,
    /// 同一有向环中的下一条半边。
    pub next: Option<usize>,
    /// 同一有向环中的前一条半边。
    pub previous: Option<usize>,
    /// 所属有向环索引。
    pub cycle: Option<usize>,
    /// 左侧所属有界面索引；无界面及退化边为 `None`。
    pub face: Option<usize>,
    /// 确定性代表来源ID；重叠atom的完整来源必须借PlanarArrangement::atom_sources。
    pub source_id: I,
    /// 起点对应的原生曲线参数。
    pub parameter_start: f32,
    /// 终点对应的原生曲线参数。
    pub parameter_end: f32,
    /// 从起点离开的有向切线。
    pub tangent: [f32; 2],
}

/// DCEL 中追踪出的一个有向边界环。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarCycle<I> {
    /// 基于来源 ID 和参数区间生成的稳定 ID。
    pub id: String,
    /// 环上的节点索引。
    pub node_ids: Vec<usize>,
    /// 环上的半边索引。
    pub half_edge_ids: Vec<usize>,
    /// 去重后的来源 ID。
    pub source_ids: Vec<I>,
    /// 曲线积分得到的有向面积。
    pub signed_area: f32,
    /// 边界的保守二维范围。
    pub bounds: PlanarBounds2D,
    /// 该边界分量所属有界面；无界边界为 `None`。
    pub face: Option<usize>,
}

/// DCEL 中的一个原子有界面。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarFace<I> {
    /// 基于全部边界分量生成的稳定面 ID。
    pub id: String,
    /// 逆时针外边界环索引。
    pub outer_cycle: usize,
    /// 顺时针孔洞边界环索引。
    pub inner_cycles: Vec<usize>,
    /// 全部边界涉及的去重来源 ID。
    pub source_ids: Vec<I>,
    /// 外边界面积减去孔洞面积后的净面积。
    pub signed_area: f32,
    /// 外边界的保守二维范围。
    pub bounds: PlanarBounds2D,
    /// 外边界被其他有界外环包含的层数。
    pub nesting_depth: usize,
}

/// 通用平面排列构建结果。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarArrangement<I> {
    /// 焊接节点。
    pub nodes: Vec<PlanarNode>,
    /// 双向半边。
    pub half_edges: Vec<PlanarHalfEdge<I>>,
    /// 仅共享atom保存的完整来源；key为min(half,twin)，参数沿该canonical half方向。
    /// 单来源沿原half字段，消费者统一借atom_sources，不把代表误当全部来源。
    pub shared_source_spans: BTreeMap<usize, Vec<PlanarSourceSpan<I>>>,
    /// 有向边界环。
    pub cycles: Vec<PlanarCycle<I>>,
    /// 由外边界和零个或多个孔洞组成的原子有界面。
    pub faces: Vec<PlanarFace<I>>,
    /// 无界面的顺时针边界环索引。
    pub unbounded_cycles: Vec<usize>,
    /// 开放连通分量数量。
    pub open_components: usize,
    /// 结构化诊断。
    pub diagnostics: Vec<PlanarDiagnostic<I>>,
}

impl<I> Default for PlanarArrangement<I> {
    fn default() -> Self {
        Self {
            nodes: Vec::new(),
            half_edges: Vec::new(),
            shared_source_spans: BTreeMap::new(),
            cycles: Vec::new(),
            faces: Vec::new(),
            unbounded_cycles: Vec::new(),
            open_components: 0,
            diagnostics: Vec::new(),
        }
    }
}
