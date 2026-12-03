//! 同一目录的手势解析与最终K投影；输入UV只取得一次资格，作者只移动一次。
use super::super::{connections::Connections, domains::Domains};
use super::*;
use crate::constraints::ParametricCurve;
use alloc::collections::BTreeSet;
use rcmg_topo::planar_arrangement::{PlanarArrangementCache, PlanarCurveInput};

pub(super) struct Endpoints {
    pub uv: [[f32; 2]; 2],
    pub points: [XYZ<f32>; 2],
}
pub(in crate::direct_body_source::line::regions) struct Work {
    pub prepared: input::Prepared,
    pub cache: PlanarArrangementCache<usize, ParametricCurve, Connections>,
    pub domains: Domains,
    pub faces: Vec<FaceId>,
}
impl Catalog {
    pub(super) fn resolve(
        &self,
        uv: [[f32; 2]; 2],
        ids: [Option<&str>; 2],
        tolerance: f32,
    ) -> Result<Endpoints, Error> {
        let endpoints = [
            self.parameters
                .input(&self.decoded, &self.coordinates, self.plane, uv[0], ids[0])?,
            self.parameters
                .input(&self.decoded, &self.coordinates, self.plane, uv[1], ids[1])?,
        ];
        let points = endpoints.map(|(_, p)| p);
        if points
            .iter()
            .any(|p| ![p.x, p.y, p.z].into_iter().all(f32::is_finite))
        {
            return Err(Error::NonFiniteInput);
        }
        input::certify_length(points, tolerance)?;
        Ok(Endpoints {
            uv: endpoints.map(|(uv, _)| uv),
            points,
        })
    }
    pub(super) fn finish(
        mut self,
        endpoints: Endpoints,
        mut inputs: Vec<PlanarCurveInput<usize, ParametricCurve>>,
        selected: &BTreeSet<usize>,
    ) -> input::Prepared {
        inputs.retain(|row| selected.contains(&row.source_id));
        self.edges.retain(|id| selected.contains(&id.0));
        self.parameters
            .curves
            .retain(|id, _| selected.contains(&id.0));
        input::Prepared {
            decoded: self.decoded,
            face_domain: None,
            plane: self.plane,
            inputs,
            loose: self.edges,
            points: endpoints.points,
            uv: endpoints.uv,
            parameter_tolerance: self.options.tolerance,
            native_curves: Some(self.parameters.curves),
        }
    }
}
