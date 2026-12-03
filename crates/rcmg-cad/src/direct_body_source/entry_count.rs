//! 作者Source仅投影表长/关联数；完整BRep权重只由Topo中性计数Owner定义。
use super::{DirectBodySource, native_parameter_entry_count};
use alloc::vec::Vec;
use rcmg_topo::{ExactBRepTableCounts, ExactCompactionError as Error};

pub(super) fn associated(source: &DirectBodySource) -> Result<usize, Error> {
    source
        .roots
        .as_ref()
        .map_or(0, Vec::len)
        .checked_add(source.analytic_curves.as_ref().map_or(0, Vec::len))
        .and_then(|n| n.checked_add(native_parameter_entry_count(source).ok()?))
        .ok_or(Error::Budget)
}

/// 不解码、不分配；只统计，不授予几何、版本、权限或根资格。
pub(super) fn source(source: &DirectBodySource) -> Result<usize, Error> {
    let count = ExactBRepTableCounts {
        vertices: source.vertices.len(),
        edges: source.edges.len(),
        loops: source.loops.len(),
        faces: source.faces.len(),
        shells: source.shells.len(),
        solids: source.solids.len(),
        pcurves: source.pcurves.len(),
    }
    .entry_count(
        source
            .loops
            .iter()
            .map(|l| l.edges.len())
            .chain(source.faces.iter().map(|f| f.inner_loops.len()))
            .chain(source.shells.iter().map(|s| s.faces.len()))
            .chain(source.solids.iter().map(|s| s.inner_shells.len())),
    )?;
    count.checked_add(associated(source)?).ok_or(Error::Budget)
}
