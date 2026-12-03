//! 已认证共享atom到同次TX child的退役关系；不搜索空间、不改旧EdgeUse。
use super::super::atoms::PendingAlias;
use super::*;
use rcmg_topo::ExactTopologyEntity;

pub(super) fn prepare(
    topology: &BRepTopology,
    plans: &[PendingAlias],
    pending: EdgeId,
    mappings: &SourceEdges,
    inserted: &mut Vec<EdgeId>,
) -> Result<BTreeMap<EdgeId, EdgeId>, Error> {
    let mut aliases = BTreeMap::new();
    for plan in plans {
        let old = mappings
            .get(&EdgeId(plan.old_source))
            .map(|children| children.get(plan.old_part).copied())
            .unwrap_or_else(|| (plan.old_part == 0).then_some(EdgeId(plan.old_source)))
            .ok_or(Error::UncertifiedJunction)?;
        let duplicate = *inserted
            .get(plan.pending_part)
            .ok_or(Error::UncertifiedJunction)?;
        if plan.old_source >= pending.0 || duplicate == old {
            return Err(Error::UncertifiedJunction);
        }
        let a = topology
            .edges
            .get(old.0)
            .ok_or(Error::UncertifiedJunction)?;
        let z = topology
            .edges
            .get(duplicate.0)
            .ok_or(Error::UncertifiedJunction)?;
        let ends = [a.start_vertex, a.end_vertex];
        let duplicate_ends = [z.start_vertex, z.end_vertex];
        // 公共批切复用同一Existing/New槽；这里核身份，不用残差或坐标补并点。
        if duplicate_ends != ends && duplicate_ends != [ends[1], ends[0]] {
            return Err(Error::UncertifiedJunction);
        }
        if aliases
            .insert(duplicate, old)
            .is_some_and(|previous| previous != old)
        {
            return Err(Error::UncertifiedJunction);
        }
    }
    inserted.retain(|edge| !aliases.contains_key(edge));
    Ok(aliases)
}

pub(super) fn validate_retirement(
    topology: &BRepTopology,
    roots: &[ExactTopologyEntity],
    aliases: &BTreeMap<EdgeId, EdgeId>,
) -> Result<(), Error> {
    if topology.loops.iter().any(|ring| {
        ring.edges
            .iter()
            .any(|edge| aliases.contains_key(&edge.edge_id))
    }) || topology
        .pcurves
        .iter()
        .any(|curve| aliases.contains_key(&curve.edge_id))
        || roots.iter().any(
            |root| matches!(root, ExactTopologyEntity::Edge(edge) if aliases.contains_key(edge)),
        )
    {
        return Err(Error::UncertifiedJunction);
    }
    Ok(())
}
