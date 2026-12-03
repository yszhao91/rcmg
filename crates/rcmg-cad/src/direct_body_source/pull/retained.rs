//! Boolean整行来源到原Source稳定名的薄投影；不搜索坐标，也不重建另一份谱系。
use super::*;
use crate::api::kernel::boolean::ExactBrepBooleanResult;

pub(super) fn insert(
    source: &DirectBodySource,
    result: &ExactBrepBooleanResult,
    preserved: &mut identity::Preserved,
) -> Result<(), Error> {
    // source与Boolean Target均来自本次同一工作Source的decode，非完整外源的稠密槽。
    // surface_work先按原公共map投影工作源，末尾按稳定ID合回；此处不得再套原全源索引。
    let mut destinations = BTreeMap::new();
    let mut bind = |kind, new, id: &String, count| {
        if new >= count {
            return Err(Error::InvalidTopology("布尔整行后继越界"));
        }
        let target = (kind, new);
        if let Some(old) = destinations.insert(id.clone(), target)
            && old != target
        {
            return Err(Error::InvalidTopology("布尔整行来源不是唯一后继"));
        }
        if let Some(old) = preserved.insert(target, id.clone())
            && old != *id
        {
            return Err(Error::InvalidTopology("布尔整行后继具有冲突旧身份"));
        }
        Ok(())
    };
    for &(old, new) in &result.retained.target_vertices {
        let row = source
            .vertices
            .get(old.0)
            .ok_or(Error::InvalidTopology("布尔原Vertex越界"))?;
        bind(
            DirectBodyElementKind::Vertex,
            new.0,
            &row.id,
            result.topology.vertices.len(),
        )?;
    }
    for &(old, new) in &result.retained.target_edges {
        let row = source
            .edges
            .get(old.0)
            .ok_or(Error::InvalidTopology("布尔原Edge越界"))?;
        bind(
            DirectBodyElementKind::Edge,
            new.0,
            &row.id,
            result.topology.edges.len(),
        )?;
    }
    for &(old, new) in &result.retained.target_loops {
        let row = source
            .loops
            .get(old.0)
            .ok_or(Error::InvalidTopology("布尔原Loop越界"))?;
        bind(
            DirectBodyElementKind::Loop,
            new.0,
            &row.id,
            result.topology.loops.len(),
        )?;
    }
    Ok(())
}
