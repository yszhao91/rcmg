//! 按公共Topo旧→新稠密映射投影作者稳定ID；不猜几何、不另实现closure或压实。
use super::{Error, Preserved};
use crate::direct_body_source::DirectBodyElementKind as Kind;
use rcmg_topo::{
    EdgeId, ExactCompactionMap, ExactTopologyEntity as E, FaceId, LoopId, ShellId, VertexId,
};
/// 只保映射仍存在的旧元素；原Kind与目标稠密表必须一一对应。
pub(in crate::direct_body_source) fn remap_preserved(
    old: &Preserved,
    map: &ExactCompactionMap,
) -> Result<Preserved, Error> {
    let mut next = Preserved::new();
    for (&(kind, at), id) in old {
        let entity = match kind {
            Kind::Vertex => E::Vertex(VertexId(at)),
            Kind::Edge => E::Edge(EdgeId(at)),
            Kind::Loop => E::Loop(LoopId(at)),
            Kind::Face => E::Face(FaceId(at)),
            Kind::Shell => E::Shell(ShellId(at)),
            Kind::Solid => E::Solid(at),
        };
        let Some(entity) = map.entity(entity) else {
            continue;
        };
        let at = match entity {
            E::Vertex(id) => id.0,
            E::Edge(id) => id.0,
            E::Loop(id) => id.0,
            E::Face(id) => id.0,
            E::Shell(id) => id.0,
            E::Solid(at) => at,
            _ => return Err(Error::InvalidTopology("压实作者身份Kind映射无效")),
        };
        if next.insert((kind, at), id.clone()).is_some() {
            return Err(Error::InvalidStableId(id.clone()));
        }
    }
    Ok(next)
}
