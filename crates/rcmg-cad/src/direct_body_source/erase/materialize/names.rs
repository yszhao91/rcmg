//! 只在完整临时候选通过codec后请求持久ID；一次线性表引用改名。
use super::*;
use alloc::format;
pub(super) struct Names {
    used: BTreeSet<String>,
    trial: Vec<String>,
    next_trial_serial: usize,
}
impl Names {
    pub(super) fn new(source: &DirectBodySource) -> Self {
        Self {
            used: index::all_ids(source).map(String::from).collect(),
            trial: Vec::new(),
            next_trial_serial: 0,
        }
    }
    pub(super) fn fresh(&mut self) -> String {
        loop {
            // 事件源预算限制旧表与新元数量；每个序号最多试一次，不重复扫预占前缀。
            let n = self.next_trial_serial;
            self.next_trial_serial += 1;
            let id = format!("__erase_trial_{n}");
            if self.used.insert(id.clone()) {
                self.trial.push(id.clone());
                return id;
            }
        }
    }
    pub(super) fn allocate(
        &mut self,
        source: &DirectBodySource,
        allocator: &mut impl FnMut() -> String,
    ) -> Result<BTreeMap<String, String>, Error> {
        // 已退役临时组织没有最终作者身份，不消耗allocator，也不能成为演化source。
        let live = index::all_ids(source).collect::<BTreeSet<_>>();
        self.trial
            .iter()
            .filter(|id| live.contains(id.as_str()))
            .map(|id| Ok((id.clone(), index::allocate_one(allocator, &mut self.used)?)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retired_temporary_shell_names_do_not_consume_persistent_identity() {
        let mut source = DirectBodySource::from_brep_with_roots(
            &rcmg_topo::BRepTopology::new(),
            1e-5,
            &[],
            &mut || panic!("empty source"),
        )
        .unwrap();
        let mut names = Names::new(&source);
        let retired = names.fresh();
        let live = names.fresh();
        source
            .vertices
            .push(crate::direct_body_source::DirectBodyVertex {
                id: live.clone(),
                position: [1., 2., 3.],
                tolerance: 1e-5,
            });
        source.roots = Some(alloc::vec![Ref {
            kind: Kind::Vertex,
            id: live.clone()
        }]);
        source.to_brep().unwrap();
        let mut calls = 0;
        let map = names
            .allocate(&source, &mut || {
                calls += 1;
                alloc::format!("persistent_{calls}")
            })
            .unwrap();
        assert_eq!(calls, 1);
        assert_eq!(map.len(), 1);
        assert!(map.contains_key(&live));
        assert!(!map.contains_key(&retired));
    }
}
