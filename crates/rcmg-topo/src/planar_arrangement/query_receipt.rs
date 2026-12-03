//! 绑定不可变输入的有界pair证据；只证明被查询关系与激活图，不冒充全目录资格。
use super::connections::PlanarConnectionPolicy;
use super::incremental::PlanarArrangementCache;
use super::intersections::PlanarIntersectionRecords;
use super::types::{PlanarArrangementCurve, PlanarArrangementOptions, PlanarCurveInput};
use alloc::collections::{BTreeMap, BTreeSet};

mod coverage;
mod pairs;
mod selection;

/// 同一获证有限Line对的实际关系；Point含原端点命中，不以坐标另加连接捷径。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarPairRelation {
    /// 原唯一求交核证实无交；也纳入本次查询memo。
    Disjoint,
    /// 一个原Point证书。
    Point,
    /// 两个有序端点证书所界定的正长度重叠。
    Overlap,
}

/// 受控查询/激活阶段的拒绝；不把未知关系当成Disjoint。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarQueryError {
    /// 重复/未知来源、同来源pair或不支持的策略/选项。
    InvalidInput,
    /// 尚未形成图或前序操作已失败；局部候选不能继续当成功回执消费。
    InvalidStage,
    /// 原Line、端口或存储表示没有获得证书。
    Uncertified,
    /// 独立pair工作或原激活端口预算耗尽。
    Budget,
    /// checked容量算术溢出。
    CapacityOverflow,
}

/// 同次输入快照的受控查询回执与唯一局部Cache暂存Owner。
///
/// 字段不公开，不可克隆/反序列化；C及P遵守原trait稳定快照和纯投影前置条件。
/// 只借完整目录，不在new时建全N图；完整Source/Frame业务资格由调用方另证。
/// 选集可多次重装，但任何pair至多求交一次；into_cache后不保留跨笔回执。
pub struct PlanarQueryReceipt<'a, I, C, P> {
    inputs: BTreeMap<&'a I, &'a C>,
    connections: P,
    options: PlanarArrangementOptions,
    max_pair_queries: usize,
    query_ports: usize,
    memo: BTreeMap<(I, I), Result<PlanarPairRelation, PlanarQueryError>>,
    spare: PlanarIntersectionRecords<I>,
    cache: Option<PlanarArrangementCache<I, C, P>>,
    coverage: Option<BTreeSet<I>>,
    exportable: bool,
    failed: bool,
}

#[cfg(test)]
mod tests;
