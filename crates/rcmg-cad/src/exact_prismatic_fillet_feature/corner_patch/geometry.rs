//! Rolling-ball 三面角的解析几何。

use rcmg_core::XYZ;
use rcmg_surface::SphericalSurface;
use rcmg_topo::{BRepTopology, CurveGeometry, EdgeId, FaceId, VertexId};

use crate::ExactFeatureError;

use super::super::{FilletGeometry, kernel};

/// 为凸球面三角选择随支撑面刚体旋转且避开全部边界的局部参数标架。
pub(super) fn patch_sphere(
    center: XYZ<f32>,
    radius: f32,
    normals: &[XYZ<f32>],
) -> Result<SphericalSurface<f32>, ExactFeatureError> {
    if normals.len() != 3 {
        return Err(ExactFeatureError::InvalidInput);
    }
    SphericalSurface::from_spherical_triangle(center, radius, [normals[0], normals[1], normals[2]])
        .ok_or_else(|| {
            kernel(
                "FILLET_CORNER_SPHERE_FRAME",
                "球面角补片无法建立两个极点均在补片外且避开全部边界的局部参数标架",
            )
        })
}

pub(super) fn rolling_ball_center(
    corner: XYZ<f32>,
    normals: &[XYZ<f32>],
    radius: f32,
    tolerance: f32,
) -> Result<XYZ<f32>, ExactFeatureError> {
    if normals.len() != 3 {
        return Err(ExactFeatureError::InvalidInput);
    }
    let determinant = normals[0].dot(normals[1].cross(normals[2]));
    if determinant.abs() <= tolerance {
        return Err(kernel(
            "FILLET_CORNER_PLANES",
            "三面角支撑平面法向线性相关，rolling-ball 球心不唯一",
        ));
    }
    let offset = -radius
        * (normals[1].cross(normals[2])
            + normals[2].cross(normals[0])
            + normals[0].cross(normals[1]))
        / determinant;
    let center = corner + offset;
    if !center.x.is_finite() || !center.y.is_finite() || !center.z.is_finite() {
        return Err(kernel(
            "FILLET_CORNER_CENTER",
            "rolling-ball 球心不是有限值",
        ));
    }
    Ok(center)
}

pub(super) fn add_common_arc(
    topology: &mut BRepTopology,
    geometry: &FilletGeometry,
    center: XYZ<f32>,
    radius: f32,
    start_vertex: VertexId,
    end_vertex: VertexId,
    tolerance: f32,
) -> Result<EdgeId, ExactFeatureError> {
    add_centered_arc(
        topology,
        center,
        radius,
        geometry.axis,
        start_vertex,
        end_vertex,
        tolerance,
    )
}

/// 由共享球心和截面法向直接构造球面/相邻补片的公共圆弧。
pub(super) fn add_centered_arc(
    topology: &mut BRepTopology,
    center: XYZ<f32>,
    radius: f32,
    section_normal: XYZ<f32>,
    start_vertex: VertexId,
    end_vertex: VertexId,
    tolerance: f32,
) -> Result<EdgeId, ExactFeatureError> {
    let start = topology.vertices[start_vertex.0].point;
    let end = topology.vertices[end_vertex.0].point;
    let start_offset = start - center;
    let end_offset = end - center;
    let start_radius = start_offset.length();
    let end_radius = end_offset.length();
    if (start_radius - radius).abs() > tolerance || (end_radius - radius).abs() > tolerance {
        return Err(kernel(
            "FILLET_CORNER_ARC_RADIUS",
            "球角公共弧端点没有落在 rolling-ball 球面上",
        ));
    }
    if section_normal.length() <= tolerance {
        return Err(kernel("FILLET_CORNER_ARC_PLANE", "球角公共弧截面法向退化"));
    }
    let mut normal = section_normal.normalize();
    if start_offset.dot(normal).abs() > tolerance || end_offset.dot(normal).abs() > tolerance {
        return Err(kernel(
            "FILLET_CORNER_ARC_PLANE",
            "球角公共弧端点没有落在圆柱轴正交截面内",
        ));
    }
    let reference_direction = start_offset / start_radius;
    let end_direction = end_offset / end_radius;
    let mut end_angle = normal
        .dot(reference_direction.cross(end_direction))
        .atan2(reference_direction.dot(end_direction));
    if end_angle.abs() <= f32::EPSILON {
        return Err(kernel("FILLET_CORNER_ARC", "球角公共弧夹角退化"));
    }
    if end_angle < 0.0 {
        normal = -normal;
        end_angle = -end_angle;
    }
    let parameter_range = (0.0, end_angle);
    let curve = CurveGeometry::CircularArc {
        center,
        normal,
        reference_direction,
        radius,
        start_angle: parameter_range.0,
        end_angle: parameter_range.1,
    };
    Ok(topology.add_edge(start_vertex, end_vertex, curve, parameter_range))
}

pub(super) fn tangent_vertex(
    tangent_vertices: &[(FaceId, VertexId)],
    face: FaceId,
) -> Result<VertexId, ExactFeatureError> {
    tangent_vertices
        .iter()
        .find_map(|(candidate, vertex)| (*candidate == face).then_some(*vertex))
        .ok_or_else(|| kernel("FILLET_CORNER_FACE", "角点支撑面缺少公共切点"))
}
