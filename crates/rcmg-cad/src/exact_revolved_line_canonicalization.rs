//! 把直线旋转面规范化为平面、圆柱或圆锥并重建参数曲线。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::{BRepTopology, CurveGeometry, ParametricCurve2D, SurfaceGeometry};

struct CanonicalCylinder {
    surface: SurfaceGeometry,
    angle_offset: f32,
    axial_offset: f32,
    axial_slope: f32,
}

/// 规范化拓扑中的直线旋转面，返回被替换的面数。
pub(crate) fn canonicalize_revolved_line_surfaces(
    topology: &mut BRepTopology,
    tolerance: f32,
) -> Result<usize, &'static str> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err("旋转直线曲面规范化容差无效");
    }
    let planar_count =
        crate::exact_revolved_planar_canonicalization::canonicalize(topology, tolerance)?;
    let replacements = topology
        .faces
        .iter()
        .filter_map(|face| {
            let recognition_tolerance = surface_tolerance(&face.surface, tolerance);
            canonical_surface(&face.surface, recognition_tolerance)
                .map(|replacement| (face.id, replacement))
        })
        .collect::<Vec<_>>();
    for (face_id, replacement) in &replacements {
        topology.faces[face_id.0].surface = replacement.surface.clone();
        if replacement.axial_slope.abs() > tolerance {
            // 更换参数坐标会改变曲面朝向。面与环必须成对反转，保持共享边有效方向不变。
            topology.faces[face_id.0].reverse_orientation();
            reverse_face_loops(topology, *face_id);
        }
        for pcurve in topology
            .pcurves
            .iter_mut()
            .filter(|pcurve| pcurve.face_id == *face_id)
        {
            let (origin, direction) = match &pcurve.curve {
                ParametricCurve2D::Line { origin, direction } => (*origin, *direction),
                _ => return Err("旋转圆柱包含非线性矩形 p-curve"),
            };
            pcurve.curve = ParametricCurve2D::Line {
                origin: [
                    origin[1] + replacement.angle_offset,
                    replacement.axial_offset + replacement.axial_slope * origin[0],
                ],
                direction: [direction[1], replacement.axial_slope * direction[0]],
            };
        }
    }
    topology
        .validate()
        .map_err(|_| "旋转直线曲面规范化破坏了拓扑引用")?;
    Ok(planar_count + replacements.len())
}

fn surface_tolerance(surface: &SurfaceGeometry, tolerance: f32) -> f32 {
    let SurfaceGeometry::CurveRevolution {
        profile: CurveGeometry::Line { start, end },
        axis_origin,
        ..
    } = surface
    else {
        return tolerance;
    };
    let scale = start
        .length()
        .max(end.length())
        .max(axis_origin.length())
        .max((*end - *start).length())
        .max(1.0);
    tolerance.max(f32::EPSILON * scale * 32.0)
}

fn reverse_face_loops(topology: &mut BRepTopology, face_id: rcmg_topo::FaceId) {
    let face = &topology.faces[face_id.0];
    let mut loops = alloc::vec![face.outer_loop];
    loops.extend_from_slice(&face.inner_loops);
    for loop_id in loops {
        let edges = &mut topology.loops[loop_id.0].edges;
        edges.reverse();
        for edge in edges.iter_mut() {
            *edge = match edge.orientation {
                rcmg_topo::EdgeOrientation::Forward => {
                    rcmg_topo::OrientedEdge::reversed(edge.edge_id)
                }
                rcmg_topo::EdgeOrientation::Reversed => {
                    rcmg_topo::OrientedEdge::forward(edge.edge_id)
                }
            };
        }
        let count = edges.len();
        for pcurve in topology
            .pcurves
            .iter_mut()
            .filter(|item| item.face_id == face_id && item.loop_id == loop_id)
        {
            pcurve.edge_index = count - 1 - pcurve.edge_index;
        }
    }
}

fn canonical_surface(surface: &SurfaceGeometry, tolerance: f32) -> Option<CanonicalCylinder> {
    let SurfaceGeometry::CurveRevolution {
        profile: CurveGeometry::Line { start, end },
        axis_origin,
        axis_direction,
        ..
    } = surface
    else {
        return None;
    };
    let axis_length = axis_direction.length();
    if !axis_length.is_finite() || axis_length <= tolerance {
        return None;
    }
    let classification_tolerance = tolerance;
    let axis = *axis_direction / axis_length;
    let start_delta = *start - *axis_origin;
    let end_delta = *end - *axis_origin;
    let start_axial = start_delta.dot(axis);
    let end_axial = end_delta.dot(axis);
    let start_radial = start_delta - axis * start_axial;
    let end_radial = end_delta - axis * end_axial;
    let reference = if start_radial.length() > classification_tolerance {
        start_radial.normalize()
    } else if end_radial.length() > classification_tolerance {
        end_radial.normalize()
    } else {
        return None;
    };
    if start_radial.cross(reference).length() > classification_tolerance
        || end_radial.cross(reference).length() > classification_tolerance
    {
        return None;
    }
    let start_radius = start_radial.dot(reference);
    let end_radius = end_radial.dot(reference);
    let axial_delta = end_axial - start_axial;
    let radial_delta = end_radius - start_radius;

    if radial_delta.abs() <= classification_tolerance
        && axial_delta.abs() > classification_tolerance
    {
        let radius = (start_radius.abs() + end_radius.abs()) * 0.5;
        if radius <= classification_tolerance {
            return None;
        }
        let frame_x = if axis.x.abs() > 0.9 {
            rcmg_core::XYZ::new(0.0, 1.0, 0.0)
        } else {
            rcmg_core::XYZ::new(1.0, 0.0, 0.0)
        };
        let frame_x = (frame_x - axis * frame_x.dot(axis)).normalize();
        let frame_y = axis.cross(frame_x);
        return Some(CanonicalCylinder {
            surface: SurfaceGeometry::Cylinder(CylindricalSurface::new(*axis_origin, axis, radius)),
            angle_offset: reference.dot(frame_y).atan2(reference.dot(frame_x)),
            axial_offset: (*start - *axis_origin).dot(axis),
            axial_slope: (*end - *start).dot(axis),
        });
    }
    None
}
