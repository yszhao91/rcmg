//! 事件临时名字与持久身份分开；可预知错误先于外部分配器。
use super::super::{DirectBodySourceError as Error, identity, index, types::*};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    format,
    string::String,
};

pub(super) struct TrialNames {
    used: BTreeSet<String>,
    next: usize,
}
impl TrialNames {
    pub(super) fn new(source: &DirectBodySource) -> Self {
        Self {
            used: index::all_ids(source).map(String::from).collect(),
            next: 0,
        }
    }
    pub(super) fn fresh(&mut self) -> String {
        loop {
            let name = format!("__surface_work_trial_{}", self.next);
            self.next += 1;
            if self.used.insert(name.clone()) {
                return name;
            }
        }
    }
}

pub(super) fn finish(
    previous: &DirectBodySource,
    next: &mut DirectBodySource,
    allocate: &mut impl FnMut() -> String,
) -> Result<BTreeMap<String, String>, Error> {
    let old = index::all_ids(previous).collect::<BTreeSet<_>>();
    let mut used = old.iter().map(|s| String::from(*s)).collect();
    let mut mapping = BTreeMap::new();
    for id in index::all_ids(next).filter(|id| !old.contains(id)) {
        mapping.insert(id.into(), index::allocate_one(allocate, &mut used)?);
    }
    identity::rename::source(next, &mapping);
    Ok(mapping)
}

pub(super) fn result(edit: &mut super::Edit, mapping: &BTreeMap<String, String>) {
    let replace = |id: &mut String| {
        if let Some(new) = mapping.get(id) {
            *id = new.clone();
        }
    };
    for id in &mut edit.primary_faces {
        replace(id);
    }
    for item in &mut edit.evolution.modified {
        for reference in &mut item.results {
            replace(&mut reference.id);
        }
    }
}
