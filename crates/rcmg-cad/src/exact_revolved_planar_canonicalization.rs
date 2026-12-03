//! 整周径向直线旋转面的平面圆盘/圆环规范化，移除人工径向缝边。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeOrientation, FaceId, FaceOrientation, OrientedEdge,
    SurfaceGeometry,
};

pub(crate) fn canonicalize(
    topology: &mut BRepTopology,
    tolerance: f32,
) -> Result<usize, &'static str> {
    let mut count = 0;
    for index in 0..topology.faces.len() {
        let face_id = FaceId(index);
        let SurfaceGeometry::CurveRevolution {
            profile: CurveGeometry::Line { start, end },
            axis_origin,
            axis_direction,
            start_angle,
            end_angle,
            ..
        } = &topology.faces[index].surface
        else {
            continue;
        };
        let axis = axis_direction.normalize();
        let delta = *end - *start;
        if delta.dot(axis).abs() > tolerance
            || ((end_angle - start_angle).abs() - core::f32::consts::TAU).abs() > tolerance
        {
            continue;
        }
        let center = *axis_origin + axis * (*start - *axis_origin).dot(axis);
        let radial = if (*end - center).length() > (*start - center).length() {
            *end - center
        } else {
            *start - center
        };
        if radial.length() <= tolerance
            || radial.cross(delta).length() > tolerance * delta.length().max(1.0)
        {
            continue;
        }
        let u = radial.normalize();
        let v = axis.cross(u);
        let plane = PlaneSurface::new(center, u, v);
        let mut circles = topology.loops[topology.faces[index].outer_loop.0]
            .edges
            .iter()
            .filter_map(|occurrence| {
                let edge = &topology.edges[occurrence.edge_id.0];
                match &edge.curve {
                    CurveGeometry::CircularArc { radius, .. } if *radius > tolerance => {
                        Some((*radius, *occurrence))
                    }
                    _ => None,
                }
            })
            .collect::<Vec<_>>();
        circles.sort_by(|a, b| b.0.total_cmp(&a.0));
        if circles.is_empty() || circles.len() > 2 {
            return Err("整周平面旋转面的圆边界无效");
        }
        let source_orientation = topology.faces[index].orientation;
        // 轮廓已统一为外环逆时针：正角度旋转时，径向向外的边生成正法向端盖，
        // 径向向内的边生成反法向端盖；负角度旋转时关系反转。
        let target_orientation = if delta.dot(u) * (end_angle - start_angle) > 0.0 {
            FaceOrientation::Forward
        } else {
            FaceOrientation::Reversed
        };
        let reverse_boundary = source_orientation != target_orientation;
        topology.faces[index].surface = SurfaceGeometry::Plane(plane);
        topology.faces[index].orientation = target_orientation;
        topology.pcurves.retain(|curve| curve.face_id != face_id);
        let outer = topology.faces[index].outer_loop;
        topology.loops[outer.0].is_outer = true;
        topology.loops[outer.0].edges = vec![orient(circles[0].1, reverse_boundary)];
        topology.faces[index].inner_loops.clear();
        if circles.len() == 2 {
            let inner = topology.add_loop(false);
            topology.loops[inner.0].edges = vec![orient(circles[1].1, reverse_boundary)];
            topology.faces[index].inner_loops.push(inner);
        }
        crate::populate_planar_face_pcurves(topology, face_id, center, u, v, tolerance)
            .map_err(|_| "整周平面旋转面参数曲线生成失败")?;
        count += 1;
    }
    Ok(count)
}

fn orient(occurrence: OrientedEdge, reverse: bool) -> OrientedEdge {
    if !reverse {
        return occurrence;
    }
    match occurrence.orientation {
        EdgeOrientation::Forward => OrientedEdge::reversed(occurrence.edge_id),
        EdgeOrientation::Reversed => OrientedEdge::forward(occurrence.edge_id),
    }
}
