//! 同一Cache分阶段资格/编辑；独立冷资格额度不能冒充最后编辑的P额度。
use super::PlanarQueryError as Error;
use super::*;
use crate::planar_arrangement::{
    connections::{PortLimit, capacity_ok},
    intersections::self_query,
    types::PlanarArrangement,
};
use alloc::collections::BTreeSet;
use core::fmt::Display;

impl<I, C, P> PlanarQueryReceipt<'_, I, C, P>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    /// 在唯一Cache选择绑定输入子集；调用方仍检查原diagnostics/旧网业务资格。
    /// 选集不等于全目录canonical证书；再次增选时可先恢复原旧网再激活pending。
    pub fn select_sources(&mut self, sources: &BTreeSet<I>) -> Result<(), Error> {
        self.select_checked(sources, self.connections.max_ports(), true)
    }

    /// 对已封完整Spatial覆盖集合做冷资格图，调用方仍核原diagnostics/atomic。
    /// 只允许在最终编辑重新按P计费后into_cache，不将源总资格额度冒充编辑额度。
    pub fn select_sources_for_qualification(
        &mut self,
        sources: &BTreeSet<I>,
        source_port_limit: usize,
    ) -> Result<(), Error> {
        if self
            .coverage
            .as_ref()
            .is_none_or(|covered| !sources.is_subset(covered))
        {
            return Err(Error::InvalidStage);
        }
        self.select_checked(sources, source_port_limit, false)
    }

    fn select_checked(
        &mut self,
        sources: &BTreeSet<I>,
        limit: usize,
        exportable: bool,
    ) -> Result<(), Error> {
        if self.failed {
            return Err(Error::InvalidStage);
        }
        let result = self.select(sources, limit);
        if result.is_err() {
            self.failed = true;
        } else {
            self.exportable = exportable;
        }
        result
    }

    /// 按同次绑定输入激活一个来源；没有外部C/P替换入口，不接受另一Frame的证据。
    pub fn activate_source(&mut self, source: &I) -> Result<(), Error> {
        let Some(cache) = &self.cache else {
            return Err(Error::InvalidStage);
        };
        let mut sources = cache.curves.keys().cloned().collect::<BTreeSet<_>>();
        sources.insert(source.clone());
        self.select_sources(&sources)
    }

    /// 当前激活图的只读视图；未建图或已失败时不能借旧图冒成功。
    pub fn arrangement(&self) -> Option<&PlanarArrangement<I>> {
        if self.failed {
            return None;
        }
        self.cache.as_ref().map(PlanarArrangementCache::arrangement)
    }

    /// 借同一原Cache的组件来源集，领域可建冷反查，不再实现DFS/DSU。
    pub fn source_components(&self) -> impl Iterator<Item = &BTreeSet<I>> {
        self.cache
            .iter()
            .filter(|_| !self.failed)
            .flat_map(|cache| cache.components.iter().map(|component| &component.sources))
    }

    /// 消费本笔回执，移交原Cache；未选证据退出，不构造第二图或保跨笔回执。
    pub fn into_cache(self) -> Result<PlanarArrangementCache<I, C, P>, Error> {
        if self.failed || !self.exportable {
            return Err(Error::InvalidStage);
        }
        self.cache.ok_or(Error::InvalidStage)
    }

    fn select(&mut self, sources: &BTreeSet<I>, port_limit: usize) -> Result<(), Error> {
        let policy = PortLimit {
            inner: &self.connections,
            limit: port_limit,
        };
        if !capacity_ok(sources.len(), &policy) {
            return Err(Error::Budget);
        }
        let curves = sources
            .iter()
            .map(|id| {
                let curve = *self.inputs.get(id).ok_or(Error::InvalidInput)?;
                Ok((id.clone(), curve.clone()))
            })
            .collect::<Result<BTreeMap<_, _>, Error>>()?;
        if let Some(cache) = &mut self.cache {
            let active = core::mem::take(&mut cache.records);
            self.spare
                .absorb(active, self.query_ports)
                .map_err(|_| Error::InvalidStage)?;
        }
        for source in sources {
            self_query(
                &mut self.spare,
                (source, &curves[source]),
                self.options.tolerance.max(1.0e-7),
                &self.connections,
            );
        }
        // 已封覆盖内的候选全部查询过；只枚举未覆盖源×当前集，冷全网时为0。
        let uncovered = sources
            .iter()
            .filter(|id| {
                self.coverage
                    .as_ref()
                    .is_none_or(|covered| !covered.contains(*id))
            })
            .cloned()
            .collect::<alloc::vec::Vec<_>>();
        for first in &uncovered {
            for second in sources {
                if first == second {
                    continue;
                }
                let second_uncovered = self
                    .coverage
                    .as_ref()
                    .is_none_or(|covered| !covered.contains(second));
                if !second_uncovered || first < second {
                    self.query_pair(first, second)?;
                }
            }
        }
        let records = self.spare.take_sources(sources);
        let mut records = records;
        // 激活才收费2K+原Point双侧/Overlap四侧；候选memo不占图端口。
        records
            .reset_ports(sources.len(), port_limit)
            .map_err(|_| Error::Budget)?;
        self.spare
            .reset_ports(0, self.query_ports)
            .map_err(|_| Error::InvalidStage)?;
        match &mut self.cache {
            Some(cache) => cache.replace_prequeried(curves, records, port_limit),
            None => {
                self.cache = Some(PlanarArrangementCache::from_prequeried(
                    curves,
                    records,
                    self.options,
                    self.connections.clone(),
                    port_limit,
                ))
            }
        }
        Ok(())
    }
}
