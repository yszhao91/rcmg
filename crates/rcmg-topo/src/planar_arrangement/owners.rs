//! 获证排列的有界Face标签传播；只用真实twin邻接，不求几何内部见证。
use super::PlanarArrangement;
use alloc::{collections::BTreeSet, vec, vec::Vec};
use core::fmt;
use rcmg_core::DisjointSet;

/// 排列Face归属传播失败，不授权返回不完整标签。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarFaceOwnerError {
    /// 显式逻辑条目预算不足；不是字节/时间或任意Owner Clone的预算。
    Budget,
    /// Face+外界或总逻辑条目数量溢出。
    CapacityOverflow,
    /// 消费的半边端点、twin、source、Face索引无效，或声明wall来源未出现。
    InvalidTopology,
    /// 种子半边不存在或其左侧不是有界Face。
    InvalidSeed,
    /// 一个连通分量收到不同的Owner标签。
    ConflictingOwners,
    /// 有界种子可沿非wall边到达统一无界面。
    UnboundedOwner,
}

impl fmt::Display for PlanarFaceOwnerError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(match self {
            Self::Budget => "排列Face归属逻辑条目超预算",
            Self::CapacityOverflow => "排列Face归属条目计数溢出",
            Self::InvalidTopology => "排列Face归属的消费引用或wall来源无效",
            Self::InvalidSeed => "排列Face归属种子没有有效的有界左侧Face",
            Self::ConflictingOwners => "排列Face连通分量收到冲突归属",
            Self::UnboundedOwner => "排列Face材料归属泄漏到无界面",
        })
    }
}

/// 在已获证DCEL中沿非wall边传播中性Owner标签，输出顺序对应原graph.faces。
///
/// wall来源阻止其全部fragment两侧相连；None统一作为真实外界sentinel参与分组。
/// seed指明所给半边的左侧Face；调用方负责证明材料侧、原来源及完整wall投影。
/// 本核只验证所消费的半边端点/twin/source/face索引，不重新证明cycle/next/坐标或面积。
/// 无seed分量输出None；多个同值seed可重复，不同值或种子连到外界均拒绝。
/// 任何分配前检查F+1+H+W+S+共享来源存储逻辑条目及溢出；不接管全局OOM或Owner的Clone/Eq成本。
/// 复用原DisjointSet；共享来源数K另计，扫描O((H+K)log(H+W)+(H+F+S)α(F))，
/// 临时空间O(F+W)，不改原图或作者身份；默认K=0且不分配共享来源副本。
pub fn label_planar_face_owners<I: Ord, O: Clone + Eq>(
    graph: &PlanarArrangement<I>,
    walls: &BTreeSet<I>,
    seeds: &[(usize, O)],
    max_entries: usize,
) -> Result<Vec<Option<O>>, PlanarFaceOwnerError> {
    use PlanarFaceOwnerError as Error;
    let count = graph
        .faces
        .len()
        .checked_add(1)
        .ok_or(Error::CapacityOverflow)?;
    let shared = graph
        .shared_source_spans
        .values()
        .try_fold(0usize, |n, rows| n.checked_add(rows.len()))
        .ok_or(Error::CapacityOverflow)?;
    let entries = [graph.half_edges.len(), walls.len(), seeds.len(), shared]
        .into_iter()
        .try_fold(count, |sum, value| sum.checked_add(value))
        .ok_or(Error::CapacityOverflow)?;
    if entries > max_entries {
        return Err(Error::Budget);
    }
    let exterior = graph.faces.len();
    let mut groups = DisjointSet::with_len(count);
    let mut seen_walls = BTreeSet::new();
    for (at, edge) in graph.half_edges.iter().enumerate() {
        let twin = graph
            .half_edges
            .get(edge.twin)
            .ok_or(Error::InvalidTopology)?;
        if edge.twin == at
            || twin.twin != at
            || twin.origin != edge.target
            || twin.target != edge.origin
            || twin.source_id != edge.source_id
            || edge.origin >= graph.nodes.len()
            || edge.target >= graph.nodes.len()
            || edge.face.is_some_and(|face| face >= exterior)
            || twin.face.is_some_and(|face| face >= exterior)
        {
            return Err(Error::InvalidTopology);
        }
        if at > edge.twin {
            continue;
        }
        let mut wall = false;
        for span in graph.atom_sources(at).ok_or(Error::InvalidTopology)? {
            if walls.contains(span.source_id) {
                seen_walls.insert(span.source_id);
                wall = true;
            }
        }
        if !wall {
            // 同Face悬桥和None↔None均沿原DSU无害自连；不借共点建立邻接。
            groups
                .union(edge.face.unwrap_or(exterior), twin.face.unwrap_or(exterior))
                .map_err(|_| Error::InvalidTopology)?;
        }
    }
    if seen_walls.len() != walls.len() {
        return Err(Error::InvalidTopology);
    }
    let outside = groups.find(exterior).map_err(|_| Error::InvalidTopology)?;
    let mut labels = vec![None; count];
    for (at, owner) in seeds {
        let face = graph
            .half_edges
            .get(*at)
            .and_then(|edge| edge.face)
            .ok_or(Error::InvalidSeed)?;
        let root = groups.find(face).map_err(|_| Error::InvalidTopology)?;
        if root == outside {
            return Err(Error::UnboundedOwner);
        }
        if labels[root].is_some_and(|previous| previous != owner) {
            return Err(Error::ConflictingOwners);
        }
        labels[root] = Some(owner);
    }
    let mut result = Vec::with_capacity(exterior);
    for face in 0..exterior {
        let root = groups.find(face).map_err(|_| Error::InvalidTopology)?;
        result.push(labels[root].cloned());
    }
    Ok(result)
}

#[cfg(test)]
mod tests;
