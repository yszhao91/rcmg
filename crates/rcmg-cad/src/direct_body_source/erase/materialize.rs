//! 一份稳定表候选；通用拓扑计划之外只做作者所有权、参数映射与身份。
use super::super::{
    DirectBodyElementEvolution, DirectBodyElementKind as Kind, DirectBodyElementRef as Ref,
    DirectBodySource, identity, index,
};
use super::{DirectBodyEraseChange, DirectBodyEraseError as Error, plan::Plan};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    string::String,
    vec::Vec,
};
mod faces;
mod names;
mod ownership;
mod surface_roots;

pub(super) struct Trial {
    pub source: DirectBodySource,
    names: names::Names,
    pub modified: BTreeMap<Ref, BTreeSet<Ref>>,
    pub representatives: BTreeMap<usize, String>,
    pub primary: Vec<String>,
}
impl Trial {
    fn relates(&mut self, old: Ref, new: Ref) {
        self.modified.entry(old).or_default().insert(new);
    }
}
pub(super) fn apply(
    previous: &DirectBodySource,
    plan: Plan,
    allocate: &mut impl FnMut() -> String,
) -> Result<DirectBodyEraseChange, Error> {
    let mut trial = Trial {
        source: previous.clone(),
        names: names::Names::new(previous),
        modified: BTreeMap::new(),
        representatives: BTreeMap::new(),
        primary: Vec::new(),
    };
    faces::apply(previous, &plan, &mut trial)?;
    ownership::apply(previous, &plan, &mut trial)?;
    identity::native::retain(&mut trial.source)?;
    // 原公共根推导只接收这次显式编辑的表；旧源在prepare已完整验证，不能收留旧损坏孤儿。
    let (topology, _) = super::super::decode::raw_tables(&trial.source)?;
    let roots = super::super::roots::explicit_ownership(&topology, None)?;
    trial.source.roots = Some(super::super::roots::stable(&trial.source, roots.roots())?);
    if let Err(error) = trial.source.to_brep() {
        // 单次删除后的面片集合不必强作manifold Shell；只按本笔真实完整报告调整组织。
        // 资格之外保原typed错误，既不降验证等级，也不改点/边/面几何或native。
        if !surface_roots::retire_pinched_shells(previous, &plan, &mut trial, &error)? {
            return Err(error.into());
        }
        let (topology, _) = super::super::decode::raw_tables(&trial.source)?;
        let roots = super::super::roots::explicit_ownership(&topology, None)?;
        trial.source.roots = Some(super::super::roots::stable(&trial.source, roots.roots())?);
        trial.source.to_brep()?;
    }
    if super::direct_body_erase_source_element_count(&trial.source)?
        > plan.budget.max_source_elements
    {
        return Err(Error::Budget);
    }
    let renames = trial.names.allocate(&trial.source, allocate)?;
    identity::rename::source(&mut trial.source, &renames);
    let resolve = |id: &String| renames.get(id).cloned().unwrap_or_else(|| id.clone());
    let modified = trial
        .modified
        .into_iter()
        .map(|(source, results)| DirectBodyElementEvolution {
            source,
            results: results
                .into_iter()
                .map(|r| Ref {
                    kind: r.kind,
                    id: resolve(&r.id),
                })
                .collect(),
        })
        .collect();
    let primary_faces = trial.primary.iter().map(resolve).collect::<Vec<_>>();
    let primary_face = if let [id] = primary_faces.as_slice() {
        Some(id.clone())
    } else {
        None
    };
    trial.source.to_brep()?;
    let evolution = identity::evolution(previous, &trial.source, modified);
    Ok(DirectBodyEraseChange {
        source: trial.source,
        removed_edges: plan.selected.into_iter().collect(),
        primary_face,
        primary_faces,
        evolution,
    })
}
