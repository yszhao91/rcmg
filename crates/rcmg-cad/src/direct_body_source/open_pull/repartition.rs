//! 相反共面侧壁的有限重分割；只复用原排列、端口证书、批切与Region装配。
use super::*;
use crate::direct_body_source::{
    DecodedDirectBody,
    line::{DirectBodyLineBudget as Budget, DirectBodyLineError as LineError},
    planar_lines,
};
use alloc::{
    boxed::Box,
    collections::{BTreeMap, BTreeSet},
};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::planar_arrangement::{PlanarArrangement, PlanarRegionBoundary};
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, FaceOrientation, LoopId, SurfaceGeometry, VertexId,
};
mod apply;
mod coverage;
pub(super) mod extension;
mod groups;
mod lineage;
mod patch;
mod plan;
mod project;
mod publish;
mod regions;
mod split;
pub(super) use apply::run;
pub(super) use groups::FaceGroups;
pub(super) use plan::prepare;
pub(super) struct Group {
    plane: PlaneSurface<f32>,
    old: Vec<FaceId>,
    graph: PlanarArrangement<usize>,
    boundaries: Vec<PlanarRegionBoundary>,
    cells: coverage::Plan,
    certificate: planar_lines::Certified<project::Key>,
    cuts: BTreeMap<usize, Vec<(f32, usize)>>,
    outer_ccw: BTreeMap<FaceId, bool>,
}
pub(super) struct Plan {
    patch: patch::Orientation,
    groups: Vec<Group>,
    base: BTreeMap<VertexId, VertexId>,
    affected: BTreeSet<FaceId>,
}
impl Plan {
    pub(super) fn affected(&self) -> &BTreeSet<FaceId> {
        &self.affected
    }
}
fn partition_error(error: LineError) -> Error {
    Error::Repartition(Box::new(error))
}
