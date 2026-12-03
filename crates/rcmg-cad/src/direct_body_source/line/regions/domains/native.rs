//! 已确认owner区域的原生Frame发布；旧pcurve按真实TX来源复用，不按近坐标找边。
use super::*;
use crate::exact_planar_pcurve::{PlanarCoordinates, PlanarFrameMap};
use alloc::collections::BTreeMap;
use rcmg_topo::{EdgeId, ParametricCurve2D, SurfaceGeometry};

pub(super) struct Frame {
    value: PlanarBRepRegionFrame,
    mapping: PlanarFrameMap,
    reverse: bool,
    curves: BTreeMap<EdgeId, ParametricCurve2D>,
}
impl Frame {
    pub fn new(scope: &Scope, id: FaceId, reverse: bool, tolerance: f32) -> Result<Self, Error> {
        let face = &scope.decoded.topology.faces[id.0];
        let SurfaceGeometry::Plane(plane) = face.surface else {
            return Err(Error::UnsupportedSource);
        };
        let mapping = PlanarCoordinates::try_new(plane, tolerance)
            .and_then(|coordinates| coordinates.frame_map(scope.plane))
            .map_err(SourceError::PlanarCoordinates)?;
        let mut curves = BTreeMap::new();
        for row in scope
            .decoded
            .topology
            .pcurves
            .iter()
            .filter(|p| p.face_id == id)
        {
            if curves
                .insert(row.edge_id, row.curve.clone())
                .is_some_and(|old| old != row.curve)
            {
                return Err(Error::UncertifiedJunction);
            }
        }
        Ok(Self {
            value: PlanarBRepRegionFrame {
                plane,
                orientation: face.orientation,
            },
            mapping,
            reverse,
            curves,
        })
    }
    pub fn apply(
        &self,
        region: &mut PlanarBRepRegion,
        origins: &BTreeMap<EdgeId, EdgeId>,
    ) -> Result<PlanarBRepRegionFrame, Error> {
        if self.reverse {
            reverse(region);
        }
        for use_ in core::iter::once(&mut region.outer)
            .chain(&mut region.inner)
            .flatten()
        {
            let original = origins
                .get(&use_.edge.edge_id)
                .unwrap_or(&use_.edge.edge_id);
            use_.pcurve = if let Some(curve) = self.curves.get(original) {
                curve.clone()
            } else {
                self.mapping
                    .curve(&use_.pcurve)
                    .map_err(SourceError::PlanarCoordinates)?
            };
        }
        Ok(self.value)
    }
}
pub(super) use crate::direct_body_source::planar_labels::reverse_region as reverse;
