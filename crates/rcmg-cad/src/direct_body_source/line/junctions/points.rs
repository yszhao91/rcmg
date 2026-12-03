//! 单笔Line只提供原Prepared的native/Key事实；证书数值共用唯一CAD适配。
use super::*;
use crate::direct_body_source::planar_lines::{self, NativeLine, Pinned};
pub(in crate::direct_body_source::line) use planar_lines::numeric::{scalar, within};
pub(super) struct Projection<'a> {
    pub prepared: &'a Prepared,
    pub new_id: usize,
}
impl planar_lines::Projection for Projection<'_> {
    type Key = VertexId;
    fn plane(&self) -> rcmg_surface::PlaneSurface<f32> {
        self.prepared.plane
    }
    fn line(&self, id: usize) -> Result<NativeLine<VertexId>, Error> {
        if id == self.new_id {
            return Ok(NativeLine {
                support: self.prepared.points,
                range: [0., 1.],
                endpoints: [None; 2],
            });
        }
        let edge = self
            .prepared
            .decoded
            .topology
            .edges
            .get(id)
            .ok_or(Error::UnsupportedIntersection)?;
        let CurveGeometry::Line { start, end } = edge.curve else {
            return Err(Error::UnsupportedIntersection);
        };
        Ok(NativeLine {
            support: [start, end],
            range: [edge.parameter_range.0, edge.parameter_range.1],
            endpoints: [Some(edge.start_vertex), Some(edge.end_vertex)],
        })
    }
    fn pinned(&self, key: VertexId) -> Result<Pinned, Error> {
        let vertex = self
            .prepared
            .decoded
            .topology
            .vertices
            .get(key.0)
            .ok_or(Error::UncertifiedJunction)?;
        Ok(Pinned {
            point: vertex.point,
            tolerance: vertex.tolerance,
        })
    }
    fn overlap_allowed(&self, a: usize, b: usize) -> bool {
        a == self.new_id || b == self.new_id
    }
}
