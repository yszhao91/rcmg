//! 只按确证的旧→新位置映射复用稳定ID；绝不按相似坐标猜测身份。
use super::{DirectBodySourceError as Error, index, types::*};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
use rcmg_topo::BRepTopology;

mod compact;
mod encode;
use encode::encode_using;
pub(super) mod native;
pub(super) mod native_plan;
pub(super) mod rename;
pub(super) use compact::remap_preserved;

pub(super) type Preserved = BTreeMap<(DirectBodyElementKind, usize), String>;

pub(super) fn old_slots(source: &DirectBodySource) -> Result<Preserved, Error> {
    Ok(index::build(source)?
        .into_iter()
        .map(|(id, location)| ((location.kind, location.index), id))
        .collect())
}

pub(super) fn encode(
    previous: &DirectBodySource,
    topology: &BRepTopology,
    preserved: &Preserved,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodySource, Error> {
    encode_using(
        previous,
        topology,
        None,
        preserved,
        allocator,
        direct_body_source_version_capabilities(previous.version)?.analytic_curves,
        None,
    )
}

/// 允许真实独立根的同一命名适配；根的推导/验证仍只由公共Topo/codec负责。
pub(super) fn encode_with_roots(
    previous: &DirectBodySource,
    topology: &BRepTopology,
    roots: &[rcmg_topo::ExactTopologyEntity],
    preserved: &Preserved,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodySource, Error> {
    encode_using(
        previous,
        topology,
        Some(roots),
        preserved,
        allocator,
        direct_body_source_version_capabilities(previous.version)?.analytic_curves,
        None,
    )
}

/// Line唯一原native计划已按DCEL/TX/压实映射形成，沿同一编码正文发布。
pub(super) fn encode_native_with_roots(
    previous: &DirectBodySource,
    topology: &BRepTopology,
    roots: &[rcmg_topo::ExactTopologyEntity],
    preserved: &Preserved,
    plans: Vec<super::native_parameters::NativeParameterDraft>,
    allocator: &mut impl FnMut() -> String,
) -> Result<DirectBodySource, Error> {
    encode_using(
        previous,
        topology,
        Some(roots),
        preserved,
        allocator,
        true,
        Some(plans),
    )
}

pub(super) fn evolution(
    previous: &DirectBodySource,
    next: &DirectBodySource,
    modified: Vec<DirectBodyElementEvolution>,
) -> DirectBodyEvolution {
    let old = index::elements(previous)
        .into_iter()
        .collect::<BTreeSet<_>>();
    let new = index::elements(next).into_iter().collect::<BTreeSet<_>>();
    let mapped_old = modified
        .iter()
        .map(|item| item.source.clone())
        .collect::<BTreeSet<_>>();
    let mapped_new = modified
        .iter()
        .flat_map(|item| item.results.iter().cloned())
        .collect::<BTreeSet<_>>();
    DirectBodyEvolution {
        deleted: old
            .iter()
            .filter(|item| !new.contains(*item) && !mapped_old.contains(*item))
            .cloned()
            .collect(),
        generated: new
            .iter()
            .filter(|item| !old.contains(*item) && !mapped_new.contains(*item))
            .cloned()
            .collect(),
        modified,
    }
}
