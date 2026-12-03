//! 缝合真实复制/复用的typed来源证书；不通过坐标或显示名称重新猜测身份。
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use rcmg_topo::{EdgeId, FaceId, LoopId, VertexId};

/// 一条来源边到结果共享边的原参数域迁移证书。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BRepSewingEdgeMap {
    /// 缝合后真正使用的共享边。
    pub target: EdgeId,
    /// 来源参数区间的首端对应结果区间首端；false时对应末端。
    pub same_parameter_direction: bool,
    /// 来源支撑曲线裁剪区间。
    pub source_range: (f32, f32),
    /// 结果共享边裁剪区间；原p-curve迁移使用同一证书。
    pub target_range: (f32, f32),
}

/// 一个输入参与面集合的真实拓扑迁移，顺序与请求inputs完全一致。
/// 未参与的元素不出现；面/环按出现位置记录，允许明确表达重复输入的一对多。
#[derive(Debug, Clone, PartialEq)]
pub struct BRepSewingInputMap {
    /// 调用方输入名，仅作诊断；消费者不得解析字符串代替typed映射。
    pub source_name: String,
    /// 原顶点到原焊接器实际复用/新增结果顶点。
    pub vertices: BTreeMap<VertexId, VertexId>,
    /// 包括所有已复用边的迁移，不只记录新建边。
    pub edges: BTreeMap<EdgeId, BRepSewingEdgeMap>,
    /// 原环到本次复制的结果环；保留所有出现位置。
    pub loops: Vec<(LoopId, LoopId)>,
    /// 原面到本次复制的结果面；保留所有出现位置。
    pub faces: Vec<(FaceId, FaceId)>,
}

#[cfg(test)]
mod tests;
