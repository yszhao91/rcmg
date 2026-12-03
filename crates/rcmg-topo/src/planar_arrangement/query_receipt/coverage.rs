//! 复用调用方唯一公共Spatial索引；Owner实扫并封入参集合的完整候选覆盖。
use super::PlanarQueryError as Error;
use super::*;
use crate::planar_arrangement::connections::project_curve;
use alloc::collections::BTreeSet;
use core::fmt::Display;
use rcmg_core::XYZ;
use rcmg_spatial::query_work::{SpatialQueryBudget, SpatialQueryWorkError};
use rcmg_spatial::{AdaptiveBoundsError, AdaptiveBoundsIndex};

impl<I, C, P> PlanarQueryReceipt<'_, I, C, P>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    /// 核全部sources有保守Line包围盒后，沿同一索引完整查询并缓存真实pair。
    /// 只为本次sources封覆盖；不把两个子集合union冒充跨集合也已验证。
    /// project是中性ID投影，None允许混合索引中的Face等非Line条目。
    pub fn cover_pairs<J: Clone + Ord + 'static>(
        &mut self,
        index: &AdaptiveBoundsIndex<J>,
        sources: &BTreeSet<I>,
        project: impl for<'b> Fn(&'b J) -> Option<&'b I>,
        work: &mut SpatialQueryBudget,
    ) -> Result<(), Error>
    where
        I: 'static,
    {
        if self.failed {
            return Err(Error::InvalidStage);
        }
        let result = self.cover(index, sources, project, work);
        if result.is_err() {
            self.failed = true;
        }
        result
    }

    fn cover<J: Clone + Ord + 'static>(
        &mut self,
        index: &AdaptiveBoundsIndex<J>,
        sources: &BTreeSet<I>,
        project: impl for<'b> Fn(&'b J) -> Option<&'b I>,
        work: &mut SpatialQueryBudget,
    ) -> Result<(), Error>
    where
        I: 'static,
    {
        let mut by_source = BTreeMap::new();
        let mut by_entry = BTreeMap::new();
        let mut known_entries = BTreeSet::new();
        for (entry, bounds) in index.entries() {
            known_entries.insert(entry);
            let Some(source) = project(entry) else {
                continue;
            };
            if !sources.contains(source) {
                continue;
            }
            let curve = *self.inputs.get(source).ok_or(Error::InvalidInput)?;
            let line =
                project_curve(source, curve, &self.connections).map_err(|_| Error::Uncertified)?;
            rcmg_spatial::query_work::validate_bounds(bounds).map_err(|_| Error::InvalidInput)?;
            if !line
                .points
                .iter()
                .all(|p| bounds.contains_point(XYZ::new(p[0], p[1], 0.)))
                || by_source.insert(source.clone(), (entry, bounds)).is_some()
            {
                return Err(Error::InvalidInput);
            }
            // 业务投影仅执行这一次；后续query只消费冻结映射，不接受漂移的callback。
            by_entry.insert(entry, source.clone());
        }
        if by_source.len() != sources.len() {
            return Err(Error::InvalidInput);
        }
        for source in sources {
            let (_, bounds) = by_source[source];
            for entry in index
                .query_aabb_budgeted(bounds, work)
                .map_err(spatial_error)?
            {
                if !known_entries.contains(entry) {
                    return Err(Error::Uncertified);
                }
                let Some(other) = by_entry.get(entry) else {
                    continue;
                };
                // 公共后端允许叶宽相误报；借同一元数据的公共AABB核再次精筛。
                // Spatial候选工作照常收费，只有保守盒真重叠才进入唯一Line求交。
                if source < other && bounds.intersects(by_source[other].1) {
                    self.query_pair(source, other)?;
                }
            }
        }
        self.coverage = Some(sources.clone());
        Ok(())
    }

    /// 原求交失败的真实canonical source IDs；只读诊断，不公开构造/修改证据。
    pub fn failed_pair(&self) -> Option<(&I, &I)> {
        self.memo
            .iter()
            .find_map(|((a, b), result)| result.is_err().then_some((a, b)))
    }
}

fn spatial_error(error: AdaptiveBoundsError) -> Error {
    match error {
        AdaptiveBoundsError::QueryWork(SpatialQueryWorkError::CounterOverflow) => {
            Error::CapacityOverflow
        }
        AdaptiveBoundsError::QueryWork(SpatialQueryWorkError::Limit { .. }) => Error::Budget,
        _ => Error::Uncertified,
    }
}
