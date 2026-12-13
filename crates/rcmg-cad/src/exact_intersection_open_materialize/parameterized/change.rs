//! 批事务中面分裂与边界分量合并的私有结果，不改变原公开分面API。
use crate::exact_intersection_open_materialize::MaterializedOpenFaceSplit;
use crate::{IntersectionMaterializeError, MaterializedIntersectionEdge};
use alloc::vec::Vec;

pub(crate) struct OpenFaceChange {
    pub(crate) split: Option<rcmg_topo::OpenFaceSplitResult>,
    pub(crate) edges: Vec<MaterializedIntersectionEdge>,
    pub(crate) start_anchor: rcmg_topo::AnchoredBoundaryPoint,
    pub(crate) end_anchor: rcmg_topo::AnchoredBoundaryPoint,
}
impl OpenFaceChange {
    pub(crate) fn into_split(
        self,
    ) -> Result<MaterializedOpenFaceSplit, IntersectionMaterializeError> {
        Ok(MaterializedOpenFaceSplit {
            split: self
                .split
                .ok_or(IntersectionMaterializeError::UnsupportedBoundaryTopology)?,
            edges: self.edges,
            start_anchor: self.start_anchor,
            end_anchor: self.end_anchor,
        })
    }
}
