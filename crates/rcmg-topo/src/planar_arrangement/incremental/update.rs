//! 原Cache更新/失效正文；query与全建共Owner，认证字段随同pair失效。
use super::super::{
    connections::capacity_ok,
    intersections::{canonical_pair, pair_query, self_query},
};
use super::*;
impl<I, C, P> PlanarArrangementCache<I, C, P>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    /// 只重算涉及变化来源的自交与曲线对，然后确定性重装 DCEL。
    pub fn update(
        &mut self,
        changes: impl IntoIterator<Item = PlanarCurveChange<I, C>>,
    ) -> PlanarIncrementalReport {
        let mut affected = BTreeSet::new();
        for change in changes {
            match change {
                PlanarCurveChange::Upsert(input) => {
                    affected.insert(input.source_id.clone());
                    self.curves.insert(input.source_id, input.curve);
                }
                PlanarCurveChange::Remove(id) => {
                    if self.curves.remove(&id).is_some() {
                        affected.insert(id);
                    }
                }
            }
        }
        if affected.is_empty() {
            return PlanarIncrementalReport::default();
        }
        // 上次认证失败不保留可能过期的相关证书；恢复容量后必须真正重算，不能永久粘红。
        if P::CERTIFIED_LINES && !self.records.uncertified.is_empty() {
            affected.extend(self.curves.keys().cloned());
        }
        self.records
            .self_hits
            .retain(|id, _| !affected.contains(id));
        self.records
            .pair_hits
            .retain(|(first, second), _| !affected.contains(first) && !affected.contains(second));
        self.records
            .overlaps
            .retain(|(first, second)| !affected.contains(first) && !affected.contains(second));
        let reused_pair_relations = self.records.pair_hits.len() + self.records.overlaps.len();
        self.records
            .line_evidence
            .retain(|(a, b), _| !affected.contains(a) && !affected.contains(b));
        self.records
            .overlap_evidence
            .retain(|(a, b), _| !affected.contains(a) && !affected.contains(b));
        self.records
            .uncertified
            .retain(|(a, b)| !affected.contains(a) && !affected.contains(b));
        self.records
            .query_coverage
            .retain(|(a, b), _| !affected.contains(a) && !affected.contains(b));
        let capacity = capacity_ok(self.curves.len(), &self.connections)
            && (!P::CERTIFIED_LINES
                || self
                    .records
                    .reset_ports(self.curves.len(), self.connections.max_ports())
                    .is_ok());
        let tolerance = self.options.tolerance.max(1.0e-7);
        let mut recomputed_self_queries = 0;
        for id in &affected {
            let Some(curve) = self.curves.get(id) else {
                continue;
            };
            recomputed_self_queries += 1;
            if capacity {
                self_query(&mut self.records, (id, curve), tolerance, &self.connections);
            } else {
                self.records.uncertified.insert((id.clone(), id.clone()));
            }
        }
        let mut pairs = BTreeSet::new();
        if capacity {
            for id in &affected {
                if self.curves.contains_key(id) {
                    for other in self.curves.keys() {
                        if id != other {
                            pairs.insert(canonical_pair(id, other).0);
                        }
                    }
                }
            }
        }
        for (first, second) in &pairs {
            if !capacity {
                continue;
            }
            pair_query(
                &mut self.records,
                (first, &self.curves[first]),
                (second, &self.curves[second]),
                tolerance,
                &self.connections,
                self.connections.max_ports(),
            );
        }
        let (components, rebuilt_components, reused_components) = rebuild_affected(
            &self.curves,
            &self.records,
            self.options,
            &self.components,
            &affected,
            &self.connections,
        );
        self.components = components;
        self.arrangement = merge(
            &self.components,
            &self.records,
            &self.curves,
            self.options,
            &self.connections,
        );
        PlanarIncrementalReport {
            changed_sources: affected.len(),
            recomputed_self_queries,
            recomputed_pair_queries: pairs.len(),
            reused_pair_relations,
            graph_rebuilt: reused_components == 0,
            rebuilt_components,
            reused_components,
        }
    }
}
