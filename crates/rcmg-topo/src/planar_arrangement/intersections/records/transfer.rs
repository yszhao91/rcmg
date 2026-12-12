//! 同次绑定输入的证据移动；不克隆事件或以存储坐标重新识别slot。
use super::*;

impl<I: Ord> PlanarIntersectionRecords<I> {
    pub(in crate::planar_arrangement) fn absorb(
        &mut self,
        mut other: Self,
        limit: usize,
    ) -> Result<(), ()> {
        // 单pair同时存在两个owner是暂存协议错误，不能append时静默覆盖。
        if other
            .self_hits
            .keys()
            .any(|key| self.self_hits.contains_key(key))
            || other
                .pair_hits
                .keys()
                .any(|key| self.pair_hits.contains_key(key))
            || other
                .line_evidence
                .keys()
                .any(|key| self.line_evidence.contains_key(key))
            || other
                .overlap_evidence
                .keys()
                .any(|key| self.overlap_evidence.contains_key(key))
        {
            return Err(());
        }
        if other
            .query_coverage
            .keys()
            .any(|key| self.query_coverage.contains_key(key))
        {
            return Err(());
        }
        self.query_coverage.append(&mut other.query_coverage);
        self.self_hits.append(&mut other.self_hits);
        self.pair_hits.append(&mut other.pair_hits);
        self.overlaps.append(&mut other.overlaps);
        self.line_evidence.append(&mut other.line_evidence);
        self.overlap_evidence.append(&mut other.overlap_evidence);
        self.uncertified.append(&mut other.uncertified);
        self.reset_ports(0, limit)
    }

    pub(in crate::planar_arrangement) fn take_sources(&mut self, sources: &BTreeSet<I>) -> Self {
        let included = |pair: &(I, I)| sources.contains(&pair.0) && sources.contains(&pair.1);
        Self {
            self_hits: take_map(&mut self.self_hits, |id| sources.contains(id)),
            pair_hits: take_map(&mut self.pair_hits, included),
            overlaps: take_set(&mut self.overlaps, included),
            line_evidence: take_map(&mut self.line_evidence, included),
            overlap_evidence: take_map(&mut self.overlap_evidence, included),
            uncertified: take_set(&mut self.uncertified, included),
            query_coverage: take_map(&mut self.query_coverage, included),
            ..Default::default()
        }
    }
}

fn take_map<K: Ord, V>(
    input: &mut BTreeMap<K, V>,
    mut selected: impl FnMut(&K) -> bool,
) -> BTreeMap<K, V> {
    let mut result = BTreeMap::new();
    for (key, value) in core::mem::take(input) {
        if selected(&key) {
            result.insert(key, value);
        } else {
            input.insert(key, value);
        }
    }
    result
}

fn take_set<K: Ord>(input: &mut BTreeSet<K>, mut selected: impl FnMut(&K) -> bool) -> BTreeSet<K> {
    let mut result = BTreeSet::new();
    for key in core::mem::take(input) {
        if selected(&key) {
            result.insert(key);
        } else {
            input.insert(key);
        }
    }
    result
}
