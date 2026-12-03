//! 唯一原pair_query入口与Hit/Miss memo；查询账不占用尚未激活的图端口账。
use super::*;
use super::{PlanarPairRelation as Relation, PlanarQueryError as Error};
use crate::planar_arrangement::intersections::{canonical_pair, pair_query};
use core::fmt::Display;

impl<'a, I, C, P> PlanarQueryReceipt<'a, I, C, P>
where
    I: Clone + Ord + Display,
    C: PlanarArrangementCurve,
    P: PlanarConnectionPolicy<I, C>,
{
    /// 借同一完整输入/Frame策略；max_pair_queries是独立候选求交工作上限。
    /// 不创建全目录图、不按全N收取图端口；本入口首片仅认证有限Line。
    pub fn new(
        inputs: &'a [PlanarCurveInput<I, C>],
        options: PlanarArrangementOptions,
        connections: P,
        max_pair_queries: usize,
    ) -> Result<Self, Error> {
        if !P::CERTIFIED_LINES || !options.tolerance.is_finite() || options.tolerance <= 0. {
            return Err(Error::InvalidInput);
        }
        let query_ports = max_pair_queries
            .checked_mul(4)
            .ok_or(Error::CapacityOverflow)?;
        let mut lookup = BTreeMap::new();
        for input in inputs {
            if lookup.insert(&input.source_id, &input.curve).is_some() {
                return Err(Error::InvalidInput);
            }
        }
        Ok(Self {
            inputs: lookup,
            connections,
            options,
            max_pair_queries,
            query_ports,
            memo: BTreeMap::new(),
            spare: PlanarIntersectionRecords::default(),
            cache: None,
            coverage: None,
            exportable: false,
            failed: false,
        })
    }

    /// 查询绑定来源的唯一pair；反向/重复和Disjoint均复用原回执，不再次求交。
    /// 任一失败使本候选不可再into_cache，不修改调用方输入或既有外部Cache。
    pub fn query_pair(&mut self, a: &I, b: &I) -> Result<Relation, Error> {
        if self.failed {
            return Err(Error::InvalidStage);
        }
        let result = self.query(a, b);
        if result.is_err() {
            self.failed = true;
        }
        result
    }

    fn query(&mut self, a: &I, b: &I) -> Result<Relation, Error> {
        if a == b {
            return Err(Error::InvalidInput);
        }
        let first = *self.inputs.get(a).ok_or(Error::InvalidInput)?;
        let second = *self.inputs.get(b).ok_or(Error::InvalidInput)?;
        let pair = canonical_pair(a, b).0;
        if let Some(outcome) = self.memo.get(&pair) {
            return *outcome;
        }
        if self
            .coverage
            .as_ref()
            .is_some_and(|covered| covered.contains(a) && covered.contains(b))
        {
            // 完整且保守的Spatial覆盖已实扫全部可能相交对；缺memo才可证无交。
            return Ok(Relation::Disjoint);
        }
        if self.memo.len() >= self.max_pair_queries {
            return Err(Error::Budget);
        }
        // 未知pair尚不在active图中；原数学正文只写spare，按独立查询容量准入。
        pair_query(
            &mut self.spare,
            (a, first),
            (b, second),
            self.options.tolerance.max(1.0e-7),
            &self.connections,
            self.query_ports,
        );
        let result = if self.spare.uncertified.contains(&pair) {
            Err(Error::Uncertified)
        } else if self.spare.overlap_evidence.contains_key(&pair) {
            Ok(Relation::Overlap)
        } else if self.spare.line_evidence.contains_key(&pair) {
            Ok(Relation::Point)
        } else if self.spare.pair_hits.contains_key(&pair) || self.spare.overlaps.contains(&pair) {
            Err(Error::Uncertified)
        } else {
            Ok(Relation::Disjoint)
        };
        self.memo.insert(pair, result);
        result
    }
}
