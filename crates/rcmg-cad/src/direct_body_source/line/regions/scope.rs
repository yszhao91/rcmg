//! 唯一Source/Frame/native目录与原编辑投影；只读目录不代表整Plane排列证书。
use super::*;
use crate::direct_body_source::{DecodedDirectBody, DirectBodyElementKind as Kind, index};
use crate::exact_planar_pcurve::PlanarCoordinates;
use alloc::collections::BTreeSet;
use rcmg_topo::{EdgeId, FaceOrientation, PCurveDomainOptions, SurfaceGeometry};
mod affected;
mod audit;
mod bounds;
mod catalog;
mod closure;
mod frames;
pub(super) mod parameters;
mod work;
pub(super) use work::Work;
pub(in crate::direct_body_source::line) struct Catalog {
    pub decoded: DecodedDirectBody,
    pub plane: PlaneSurface<f32>,
    pub coordinates: PlanarCoordinates,
    pub edges: Vec<EdgeId>,
    pub faces: Vec<FaceId>,
    pub orientation: FaceOrientation,
    pub options: PCurveDomainOptions,
    parameters: parameters::Parameters,
}
impl Catalog {
    pub fn working_curve(&self, id: EdgeId) -> Result<&rcmg_topo::ParametricCurve2D, Error> {
        self.parameters
            .curves
            .get(&id)
            .ok_or(Error::UncertifiedJunction)
    }
    pub fn vertex_uv(&self, id: rcmg_topo::VertexId) -> Result<[f32; 2], Error> {
        self.parameters
            .vertices
            .get(&id)
            .copied()
            .ok_or(Error::UncertifiedJunction)
    }
    pub fn edge_input(
        &self,
        id: EdgeId,
        tolerance: f32,
        check: impl FnMut([XYZ<f32>; 2]) -> Result<(), Error>,
    ) -> Result<
        rcmg_topo::planar_arrangement::PlanarCurveInput<usize, crate::constraints::ParametricCurve>,
        Error,
    > {
        let e = &self.decoded.topology.edges[id.0];
        input::native_edge_input(
            &self.decoded,
            &self.coordinates,
            id,
            tolerance,
            Some([
                self.vertex_uv(e.start_vertex)?,
                self.vertex_uv(e.end_vertex)?,
            ]),
            // Source已完整decode，且原Line/Frame/native端点关系已在本Scope取得资格。
            input::LineLengthPolicy::RepresentedNonzero,
            check,
        )
    }
}
