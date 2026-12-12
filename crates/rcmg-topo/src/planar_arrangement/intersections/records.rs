//! 同一Records拥有Point/Overlap缓存与派生计费；默认Metric不分配重叠证据。
use super::{PlanarCurveIntersection, query::LineEvidence};
mod transfer;
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
// 内部同一pair的覆盖缓存别名，不定义第二份报告或错误数据。
type PairQueryCoverage<I> = BTreeMap<
    (I, I),
    Result<Vec<rcmg_curve::UnresolvedCurveRegion<f32>>, rcmg_curve::CurveIntersectionError>,
>;
#[derive(Debug, Clone)]
pub(in crate::planar_arrangement) struct PlanarIntersectionRecords<I> {
    pub self_hits: BTreeMap<I, Vec<PlanarCurveIntersection>>,
    pub pair_hits: BTreeMap<(I, I), Vec<PlanarCurveIntersection>>,
    pub overlaps: BTreeSet<(I, I)>,
    pub line_evidence: BTreeMap<(I, I), LineEvidence>,
    pub overlap_evidence: BTreeMap<(I, I), [LineEvidence; 2]>,
    base_ports: usize,
    pair_ports: usize,
    pub uncertified: BTreeSet<(I, I)>,
    /// 同次查询的原覆盖区间/错误，不从点数或诊断字符串反推质量。
    pub query_coverage: PairQueryCoverage<I>,
}

impl<I> Default for PlanarIntersectionRecords<I> {
    fn default() -> Self {
        Self {
            self_hits: BTreeMap::new(),
            pair_hits: BTreeMap::new(),
            overlaps: BTreeSet::new(),
            line_evidence: BTreeMap::new(),
            overlap_evidence: BTreeMap::new(),
            base_ports: 0,
            pair_ports: 0,
            uncertified: BTreeSet::new(),
            query_coverage: BTreeMap::new(),
        }
    }
}

impl<I: Ord> PlanarIntersectionRecords<I> {
    /// 每source两端+每hit双侧，fresh/update统一重建计数；不增加消费者额度。
    pub(in crate::planar_arrangement) fn reset_ports(
        &mut self,
        sources: usize,
        limit: usize,
    ) -> Result<(), ()> {
        let base = sources.checked_mul(2).ok_or(())?;
        let pair = self
            .pair_hits
            .values()
            .try_fold(0usize, |sum, hits| {
                sum.checked_add(hits.len().checked_mul(2)?)
            })
            .ok_or(())?;
        if base.checked_add(pair).is_none_or(|n| n > limit) {
            return Err(());
        }
        self.base_ports = base;
        self.pair_ports = pair;
        Ok(())
    }
    /// 原pair替换也先扣原账，全部checked后才更改计数并允许写Records。
    pub(in crate::planar_arrangement) fn admit_pair(
        &mut self,
        pair: &(I, I),
        hits: usize,
        limit: usize,
    ) -> Result<(), ()> {
        let old = self
            .pair_hits
            .get(pair)
            .map_or(0, Vec::len)
            .checked_mul(2)
            .ok_or(())?;
        let incoming = hits.checked_mul(2).ok_or(())?;
        let next = self
            .pair_ports
            .checked_sub(old)
            .and_then(|n| n.checked_add(incoming))
            .ok_or(())?;
        if self.base_ports.checked_add(next).is_none_or(|n| n > limit) {
            return Err(());
        }
        self.pair_ports = next;
        Ok(())
    }
    /// 同一pair的slot必须保同一证据，不能以RN点/最近点反查另一个端点。
    pub(in crate::planar_arrangement) fn evidence(
        &self,
        pair: &(I, I),
        slot: usize,
    ) -> Option<&LineEvidence> {
        match (
            self.line_evidence.get(pair),
            self.overlap_evidence.get(pair),
        ) {
            (Some(point), None) if slot == 0 => Some(point),
            (None, Some(ends)) => ends.get(slot),
            _ => None,
        }
    }
}
