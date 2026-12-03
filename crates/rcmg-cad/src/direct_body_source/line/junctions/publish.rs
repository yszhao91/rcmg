//! 一次原公共批切分，随后沿原命名/演化/codec发布同一份源候选。
use super::super::super::{
    DirectBodyElementKind as Kind, DirectBodySourceError as SourceError, validate,
};
use super::*;
use rcmg_topo::{
    BRepTopology, EdgeId, EdgeSplitRequest, EdgeSplitVertex, EdgeSplitVertexPoint, FaceId, ShellId,
};

mod aliases;
#[path = "publish/native.rs"]
mod native;
#[path = "publish/receipts.rs"]
mod receipts;
#[path = "publish/split.rs"]
mod split;

/// 原方向子边映射；只含本次确有切分的源，未切分者沿原EdgeId。
pub(in crate::direct_body_source::line) type SourceEdges = BTreeMap<EdgeId, Vec<EdgeId>>;

/// 原单面/开放链消费者不改入口，沿同一publish正文提供无压实计划。
pub(in crate::direct_body_source::line) fn apply(
    previous: &DirectBodySource,
    prepared: Prepared,
    network: Network,
    budget: Budget,
    preserved: &mut identity::Preserved,
    allocator: &mut impl FnMut() -> String,
    partition: impl FnOnce(
        &mut BRepTopology,
        &[EdgeId],
        &SourceEdges,
    ) -> Result<Vec<(FaceId, Vec<FaceId>)>, Error>,
) -> Result<DirectBodyLineChange, Error> {
    apply_with_regions(
        previous,
        prepared,
        network,
        budget,
        preserved,
        allocator,
        |t, e, m, _| {
            Ok(RegionPublication {
                changes: partition(t, e, m)?,
                shell_changes: Vec::new(),
                seeds: None,
                retired_loops: Vec::new(),
                primary_face: None,
            })
        },
    )
}
/// 新区域装配只提供真实域/roots，批切分、命名、预算和发布正文仍唯一。
pub(in crate::direct_body_source::line) struct RegionPublication {
    pub changes: Vec<(FaceId, Vec<FaceId>)>,
    pub shell_changes: Vec<(ShellId, Vec<ShellId>)>,
    pub seeds: Option<Vec<rcmg_topo::ExactTopologyEntity>>,
    pub retired_loops: Vec<rcmg_topo::LoopId>,
    pub primary_face: Option<FaceId>,
}

mod transaction;
pub(in crate::direct_body_source::line) use transaction::apply_with_regions;
