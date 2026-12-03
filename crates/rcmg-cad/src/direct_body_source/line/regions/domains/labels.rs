//! Line原材料域只提供Scope投影；原Loop/wall/seeds正文由CAD唯一共享Owner负责。
use super::*;
use rcmg_topo::{EdgeId, planar_arrangement::PlanarArrangement};
pub(super) struct Projection(super::super::super::super::planar_labels::Projection);
impl Projection {
    pub fn new(scope: &Scope, budget: Budget) -> Result<(Self, Vec<bool>), Error> {
        let (labels, signs) = super::super::super::super::planar_labels::Projection::new(
            &scope.decoded.topology,
            &scope.faces,
            budget.max_source_elements,
            |edge: EdgeId| {
                scope
                    .edges
                    .binary_search(&edge)
                    .map(|_| edge.0)
                    .map_err(|_| Error::UncertifiedJunction)
            },
            |vertex| scope.vertex_uv(vertex),
        )?;
        Ok((Self(labels), signs))
    }
    pub fn owners(
        &self,
        graph: &PlanarArrangement<usize>,
        budget: Budget,
    ) -> Result<Vec<Option<FaceId>>, Error> {
        self.0.owners(graph, budget.max_source_elements)
    }
}
