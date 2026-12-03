//! 端面与本次半径圆柱的原公开截线核；轴心必须属于所传站点半径。
use super::*;
pub(in crate::exact_prismatic_fillet_feature) fn add_end_arc(
    topology: &mut BRepTopology,
    face_id: FaceId,
    geometry: &FilletGeometry,
    radius: f32,
    start_vertex: VertexId,
    end_vertex: VertexId,
    tolerance: f32,
) -> Result<EdgeId, ExactFeatureError> {
    let plane = exact_face_plane(topology, face_id, tolerance)?;
    let center = super::super::geometry::center_for_radius(
        geometry.source_start,
        geometry.bisector,
        geometry.interior_angle,
        radius,
    );
    let cylinder = CylindricalSurface::new(center, geometry.axis, radius);
    let curve = match intersect_plane_cylinder(plane, cylinder, tolerance)
        .map_err(|error| kernel_display("FILLET_END_CONIC", error))?
    {
        PlaneCylinderIntersection::Circle(value) => ExactIntersectionCurve3::Circle(value),
        PlaneCylinderIntersection::Ellipse(value) => ExactIntersectionCurve3::Ellipse(value),
        _ => return Err(kernel("FILLET_END_CONIC", "圆角端面没有产生圆或椭圆截线")),
    };
    let start = topology.vertices[start_vertex.0].point;
    let end = topology.vertices[end_vertex.0].point;
    let range = conic_range(&curve, start, end)?;
    let (curve, parameter_range) =
        brep_curve(&curve, range).map_err(|error| kernel_display("FILLET_END_CURVE", error))?;
    Ok(topology.add_edge(start_vertex, end_vertex, curve, parameter_range))
}

#[cfg(test)]
mod tests;
