//! CAD有向侧壁覆盖政策；只消费同一次获证DCEL和公共Owner标签，不求交、不焊点。
//! 同次Graph/Owner证书仅规划有向覆盖；发布仍须扫掠、批切、装配及完整Source审核。
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_topo::{
    FaceId,
    planar_arrangement::{PlanarArrangement, PlanarFaceOwnerError, label_planar_face_owners},
};

/// 材料面的世界有向法线相对于本组获证公共Plane框的符号。
/// 必须由原Frame/Face sense认证，不由distance、FaceId或环起点猜测。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sense {
    Positive,
    Negative,
}

/// 原Loop出现位置投影；孔材料侧和source参数方向由原labels适配提供。
pub struct Operand<'a, I> {
    pub walls: &'a BTreeSet<I>,
    pub seeds: &'a [(usize, FaceId)],
    pub senses: &'a BTreeMap<FaceId, Sense>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    Existing,
    Swept,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetainedCell {
    pub region: usize,
    pub source: FaceId,
    pub origin: Origin,
    pub sense: Sense,
}
#[derive(Debug)]
pub struct Plan {
    /// 索引借原planar_region_boundaries的同序结果；孔不在此重算或删除。
    pub retained: Vec<RetainedCell>,
    /// 同一cell两个相反有向覆盖抵消；不代表整个Source为NoOp。
    pub cancelled: Vec<usize>,
    pub cancelled_owners: BTreeSet<FaceId>,
}
#[derive(Debug)]
pub enum Error {
    Budget,
    Owner(PlanarFaceOwnerError),
    MissingSense,
    SameSenseOverlap,
    BoundaryCount,
}

/// 两个已通过原数值/完整DCEL/净边界证书的operand在同一图上的有向覆盖。
/// 调用方仍须原生port/world残差、跨Plane碰撞、批切、装配和完整Source验证。
/// 每个operand独立借公共Owner一次，正面积重叠旧owner冲突不能被抵消规则隐藏。
pub fn plan<I: Ord>(
    graph: &PlanarArrangement<I>,
    region_count: usize,
    existing: Operand<'_, I>,
    swept: Operand<'_, I>,
    max_entries: usize,
) -> Result<Plan, Error> {
    if graph.faces.len() != region_count {
        return Err(Error::BoundaryCount);
    }
    // 逻辑工作项同时预付两次Owner及一次cell裁决；不重置各遍历的工作账本。
    let shared = graph
        .shared_source_spans
        .values()
        .try_fold(0usize, |n, rows| {
            n.checked_add(rows.len()).ok_or(Error::Budget)
        })?;
    let base = [graph.faces.len(), 1, graph.half_edges.len(), shared]
        .into_iter()
        .try_fold(0usize, |n, x| n.checked_add(x).ok_or(Error::Budget))?;
    let charged = [
        base,
        base,
        existing.walls.len(),
        existing.seeds.len(),
        swept.walls.len(),
        swept.seeds.len(),
        region_count,
    ]
    .into_iter()
    .try_fold(0usize, |n, x| n.checked_add(x).ok_or(Error::Budget))?;
    if charged > max_entries {
        return Err(Error::Budget);
    }
    let old = label_planar_face_owners(graph, existing.walls, existing.seeds, max_entries)
        .map_err(Error::Owner)?;
    let new = label_planar_face_owners(graph, swept.walls, swept.seeds, max_entries)
        .map_err(Error::Owner)?;
    combine(&old, &new, existing.senses, swept.senses)
}

fn combine(
    old: &[Option<FaceId>],
    new: &[Option<FaceId>],
    old_senses: &BTreeMap<FaceId, Sense>,
    new_senses: &BTreeMap<FaceId, Sense>,
) -> Result<Plan, Error> {
    if old.len() != new.len() {
        return Err(Error::BoundaryCount);
    }
    let mut result = Plan {
        retained: Vec::new(),
        cancelled: Vec::new(),
        cancelled_owners: BTreeSet::new(),
    };
    for (region, (&a, &b)) in old.iter().zip(new).enumerate() {
        let sense =
            |map: &BTreeMap<FaceId, Sense>, id| map.get(&id).copied().ok_or(Error::MissingSense);
        let keep = match (a, b) {
            (None, None) => None,
            (Some(id), None) => Some((id, Origin::Existing, sense(old_senses, id)?)),
            (None, Some(id)) => Some((id, Origin::Swept, sense(new_senses, id)?)),
            (Some(first), Some(second)) => {
                if sense(old_senses, first)? == sense(new_senses, second)? {
                    // 此片未实现通用同向重叠合并；不能认作无碰撞或选择较小FaceId。
                    return Err(Error::SameSenseOverlap);
                }
                result.cancelled.push(region);
                result.cancelled_owners.insert(first);
                None
            }
        };
        if let Some((source, origin, sense)) = keep {
            result.retained.push(RetainedCell {
                region,
                source,
                origin,
                sense,
            });
        }
    }
    Ok(result)
}

#[cfg(test)]
#[path = "coverage_tests.rs"]
mod tests;
