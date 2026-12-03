//! 原单笔Line业务适配；多source核仍只有planar_lines同一证书正文。
use super::*;
pub(super) type Certified = crate::direct_body_source::planar_lines::Certified<VertexId>;
pub(super) fn build(
    prepared: &Prepared,
    graph: &PlanarArrangement<usize>,
    curves: &BTreeMap<usize, [[f32; 2]; 2]>,
    budget: Budget,
    tolerance: f32,
    new_id: usize,
) -> Result<Certified, Error> {
    crate::direct_body_source::planar_lines::build(
        &super::points::Projection { prepared, new_id },
        graph,
        curves,
        budget,
        tolerance,
    )
}
