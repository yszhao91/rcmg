//! 最初操作数的完整复制谱系；源槽与当前结果槽不可跨事务复用。
use crate::{BRepAppendMap, RebuiltBooleanShells};
use alloc::{collections::BTreeMap, string::String, vec::Vec};
use rcmg_topo::{BRepTopology, EdgeId, ExactCompactionMap, LoopId, VertexId};
mod proof;
#[cfg(test)]
mod tests;

/// 只记录真实复制路径且几何、原生参数、端口或有序环未变的子形。
/// 每对为(最初操作数槽,当前结果槽)，不表示近似几何匹配，也不持久化。
/// 当前精确字段资格覆盖Line/Arc/CircularArc及Line/圆/椭圆pcurve；其它型不猜身份。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExactBrepBooleanRetained {
    /// Target原顶点到当前结果顶点。
    pub target_vertices: Vec<(VertexId, VertexId)>,
    /// Target原整边到当前结果边；切段不继承完整父边身份。
    pub target_edges: Vec<(EdgeId, EdgeId)>,
    /// Target原完整有序环及pcurve到当前结果环。
    pub target_loops: Vec<(LoopId, LoopId)>,
    /// Tool原顶点到当前结果顶点。
    pub tool_vertices: Vec<(VertexId, VertexId)>,
    /// Tool原整边到当前结果边。
    pub tool_edges: Vec<(EdgeId, EdgeId)>,
    /// Tool原完整有序环及pcurve到当前结果环。
    pub tool_loops: Vec<(LoopId, LoopId)>,
}

pub(crate) fn from_operands(
    inputs: [(&BRepTopology, &BRepAppendMap); 2],
    rebuilt: &RebuiltBooleanShells,
) -> ExactBrepBooleanRetained {
    let [target, tool] = inputs.map(|(source, appended)| proof::operand(source, appended, rebuilt));
    ExactBrepBooleanRetained {
        target_vertices: target.vertices,
        target_edges: target.edges,
        target_loops: target.loops,
        tool_vertices: tool.vertices,
        tool_edges: tool.edges,
        tool_loops: tool.loops,
    }
}

impl ExactBrepBooleanRetained {
    pub(super) fn compact(&mut self, map: &ExactCompactionMap) -> Result<(), String> {
        remap(&mut self.target_vertices, &map.vertices, |id| id.0)?;
        remap(&mut self.tool_vertices, &map.vertices, |id| id.0)?;
        remap(&mut self.target_edges, &map.edges, |id| id.0)?;
        remap(&mut self.tool_edges, &map.edges, |id| id.0)?;
        remap(&mut self.target_loops, &map.loops, |id| id.0)?;
        remap(&mut self.tool_loops, &map.loops, |id| id.0)
    }
}
fn remap<T: Copy + Ord>(
    rows: &mut Vec<(T, T)>,
    map: &[Option<T>],
    index: impl Fn(T) -> usize,
) -> Result<(), String> {
    let mut old_seen = BTreeMap::new();
    let mut new_seen = BTreeMap::new();
    let mut result = Vec::with_capacity(rows.len());
    for &(old, mid) in rows.iter() {
        let new = map.get(index(mid)).ok_or("完整复制谱系结果槽越界")?;
        if let Some(new) = *new {
            if old_seen.insert(old, new).is_some() || new_seen.insert(new, old).is_some() {
                return Err("完整复制谱系不是一对一".into());
            }
            result.push((old, new));
        }
    }
    *rows = result;
    Ok(())
}
