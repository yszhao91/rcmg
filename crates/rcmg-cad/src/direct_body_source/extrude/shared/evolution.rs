//! 已保留base的演化只反映真实数据变化；新top不能使原引用变歧义。
use super::*;
use alloc::vec;

pub(in crate::direct_body_source::extrude) fn retained_evolution(
    previous: &DirectBodySource,
    decoded: &DecodedDirectBody,
    next: &DirectBodySource,
    preserved: &identity::Preserved,
    mut provenance: DirectBodyEvolution,
) -> Result<DirectBodyEvolution, Error> {
    let after = index::build(next)?;
    let mut invalid_base = false;
    provenance.modified.retain_mut(|item| {
        let Some(output) = after.get(&item.source.id) else {
            return true;
        };
        if output.kind != item.source.kind
            || preserved.get(&(output.kind, output.index)) != Some(&item.source.id)
        {
            return true;
        }
        let Some(input) = decoded.index.get(&item.source.id) else {
            invalid_base = true;
            return false;
        };
        if input.kind != item.source.kind {
            invalid_base = true;
            return false;
        }
        let a = input.index;
        let b = output.index;
        use DirectBodyElementKind::*;
        let unchanged = match item.source.kind {
            Vertex => previous.vertices[a] == next.vertices[b],
            Edge => previous.edges[a] == next.edges[b],
            Loop => previous.loops[a] == next.loops[b],
            Face => previous.faces[a] == next.faces[b],
            Shell => previous.shells[a] == next.shells[b],
            Solid => previous.solids[a] == next.solids[b],
        };
        if matches!(item.source.kind, Vertex | Edge) && !unchanged {
            // 已承诺base原行不变；不能只保名字却偷偷改支撑、native trim或Vertex精度。
            invalid_base = true;
            return false;
        }
        if unchanged {
            false
        } else {
            item.results = vec![item.source.clone()];
            true
        }
    });
    if invalid_base {
        return Err(Error::SurfaceWorkSharedTopology);
    }
    Ok(identity::evolution(previous, next, provenance.modified))
}
