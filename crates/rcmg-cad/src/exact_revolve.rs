//! 平面精确区域绕共面轴生成解析 B-Rep 实体。

extern crate alloc;
use crate::{ExactProfileLoop, ExactProfileRegion};
use alloc::{
    format,
    string::{String, ToString},
    vec::Vec,
};
use core::f32::consts::TAU;
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, FaceId, FaceOrientation, OrientedEdge,
    ParametricCurve2D, ShellId, SurfaceGeometry,
};

use crate::exact_edge_direction::CanonicalEdgeDirection;

/// 旋转生成元素类型。
#[derive(Debug, Clone, Copy)]
pub enum RevolvedElement {
    /// 顶点。
    Vertex(rcmg_topo::VertexId),
    /// 边。
    Edge(EdgeId),
    /// 面。
    Face(FaceId),
    /// 壳。
    Shell(ShellId),
    /// 实体。
    Solid(usize),
}
/// 来源对象、生成角色与精确元素的对应关系。
#[derive(Debug, Clone)]
pub struct RevolvedProvenance {
    /// 来源稳定名称。
    pub source_name: String,
    /// 生成角色。
    pub role: String,
    /// 精确元素。
    pub element: RevolvedElement,
}
/// 精确旋转结果。
#[derive(Debug, Clone)]
pub struct ExactRevolveResult {
    /// 权威拓扑。
    pub topology: BRepTopology,
    /// 来源映射。
    pub provenance: Vec<RevolvedProvenance>,
}

/// 精确旋转请求。
pub struct ExactRevolveRequest<'a> {
    /// 待旋转的精确轮廓区域。
    pub regions: &'a [ExactProfileRegion],
    /// 轮廓平面原点。
    pub plane_origin: XYZ<f32>,
    /// 轮廓平面 U 轴。
    pub plane_u: XYZ<f32>,
    /// 轮廓平面 V 轴。
    pub plane_v: XYZ<f32>,
    /// 旋转轴原点。
    pub axis_origin: XYZ<f32>,
    /// 旋转轴方向。
    pub axis_direction: XYZ<f32>,
    /// 有符号旋转角度，单位为弧度。
    pub angle: f32,
    /// 几何与拓扑容差。
    pub tolerance: f32,
}

/// 使用具名请求将平面区域绕平面内轴旋转。
pub fn revolve_exact_regions_request(
    request: ExactRevolveRequest<'_>,
) -> Result<ExactRevolveResult, &'static str> {
    let ExactRevolveRequest {
        regions,
        plane_origin,
        plane_u,
        plane_v,
        axis_origin,
        axis_direction,
        angle,
        tolerance,
    } = request;
    if regions.is_empty() {
        return Err("精确旋转至少需要一个区域");
    }
    if !angle.is_finite() || angle.abs() <= tolerance || angle.abs() > TAU + tolerance {
        return Err("精确旋转角无效");
    }
    let axis = unit(axis_direction).ok_or("精确旋转轴退化")?;
    let normal = unit(plane_u.cross(plane_v)).ok_or("精确旋转平面退化")?;
    if axis.dot(normal).abs() > 1.0e-4 {
        return Err("旋转轴必须位于轮廓平面内");
    }
    let radial = unit(normal.cross(axis)).ok_or("旋转径向退化")?;
    let full = (angle.abs() - TAU).abs() <= tolerance;
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    for region in regions {
        validate_side(region, axis_origin, radial, tolerance)?;
        let outer = crate::exact_profile_orientation::canonical_loop(
            &region.outer,
            true,
            plane_origin,
            plane_u,
            plane_v,
            tolerance,
        )?;
        let holes = region
            .holes
            .iter()
            .map(|hole| {
                crate::exact_profile_orientation::canonical_loop(
                    hole,
                    false,
                    plane_origin,
                    plane_u,
                    plane_v,
                    tolerance,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let mut built = Vec::new();
        built.push(build_loop(
            &mut topology,
            RevolveLoopBuildRequest {
                profile: &outer,
                is_outer: true,
                origin: axis_origin,
                axis,
                angle,
                full,
                tolerance,
            },
            &mut provenance,
        )?);
        for hole in &holes {
            built.push(build_loop(
                &mut topology,
                RevolveLoopBuildRequest {
                    profile: hole,
                    is_outer: false,
                    origin: axis_origin,
                    axis,
                    angle,
                    full,
                    tolerance,
                },
                &mut provenance,
            )?);
        }
        let mut faces = built
            .iter()
            .flat_map(|value| value.side_faces.iter().copied())
            .collect::<Vec<_>>();
        if !full {
            let end_origin = rotate(plane_origin, axis_origin, axis, angle);
            let end_u = rotate_vector(plane_u, axis, angle);
            let end_v = rotate_vector(plane_v, axis, angle);
            let start = topology.add_face(
                SurfaceGeometry::Plane(PlaneSurface::new(plane_origin, plane_u, plane_v)),
                built[0].start_loop.ok_or("部分旋转缺少起始截面环")?,
            );
            let end = topology.add_face(
                SurfaceGeometry::Plane(PlaneSurface::new(end_origin, end_u, end_v)),
                built[0].end_loop.ok_or("部分旋转缺少结束截面环")?,
            );
            if angle > 0.0 {
                topology.faces[start.0].orientation = FaceOrientation::Reversed;
            } else {
                topology.faces[end.0].orientation = FaceOrientation::Reversed;
            }
            for value in built.iter().skip(1) {
                topology.faces[start.0]
                    .add_inner_loop(value.start_loop.ok_or("部分旋转孔缺少起始截面环")?);
                topology.faces[end.0]
                    .add_inner_loop(value.end_loop.ok_or("部分旋转孔缺少结束截面环")?);
            }
            crate::populate_planar_face_pcurves(
                &mut topology,
                start,
                plane_origin,
                plane_u,
                plane_v,
                tolerance,
            )
            .map_err(|_| "精确旋转起始端 p-curve 生成失败")?;
            crate::populate_planar_face_pcurves(
                &mut topology,
                end,
                end_origin,
                end_u,
                end_v,
                tolerance,
            )
            .map_err(|_| "精确旋转结束端 p-curve 生成失败")?;
            provenance.push(source(
                &region.source_name,
                "section_start_face",
                RevolvedElement::Face(start),
            ));
            provenance.push(source(
                &region.source_name,
                "section_end_face",
                RevolvedElement::Face(end),
            ));
            faces.extend([start, end]);
        }
        let shell = topology.add_shell(true);
        for face in faces {
            topology.shells[shell.0].add_face(face);
        }
        let solid = topology.add_solid(shell);
        provenance.push(source(
            &region.source_name,
            "result_shell",
            RevolvedElement::Shell(shell),
        ));
        provenance.push(source(
            &region.source_name,
            "result_solid",
            RevolvedElement::Solid(solid),
        ));
    }
    topology
        .validate()
        .map_err(|_| "精确旋转结果拓扑引用无效")?;
    Ok(ExactRevolveResult {
        topology,
        provenance,
    })
}

/// 旧位置参数入口的函数指针类型。
pub type RevolveExactRegionsFn = fn(
    &[ExactProfileRegion],
    XYZ<f32>,
    XYZ<f32>,
    XYZ<f32>,
    XYZ<f32>,
    XYZ<f32>,
    f32,
    f32,
) -> Result<ExactRevolveResult, &'static str>;

/// 兼容旧调用形式。
pub const REVOLVE_EXACT_REGIONS: RevolveExactRegionsFn =
    |regions, plane_origin, plane_u, plane_v, axis_origin, axis_direction, angle, tolerance| {
        revolve_exact_regions_request(ExactRevolveRequest {
            regions,
            plane_origin,
            plane_u,
            plane_v,
            axis_origin,
            axis_direction,
            angle,
            tolerance,
        })
    };
pub use REVOLVE_EXACT_REGIONS as revolve_exact_regions;

struct BuiltLoop {
    start_loop: Option<rcmg_topo::LoopId>,
    end_loop: Option<rcmg_topo::LoopId>,
    side_faces: Vec<FaceId>,
}
struct RevolveLoopBuildRequest<'a> {
    profile: &'a ExactProfileLoop,
    is_outer: bool,
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    angle: f32,
    full: bool,
    tolerance: f32,
}
fn build_loop(
    topology: &mut BRepTopology,
    request: RevolveLoopBuildRequest<'_>,
    provenance: &mut Vec<RevolvedProvenance>,
) -> Result<BuiltLoop, &'static str> {
    let RevolveLoopBuildRequest {
        profile,
        is_outer,
        origin,
        axis,
        angle,
        full,
        tolerance,
    } = request;
    let count = profile.edges.len();
    if count < 2 {
        return Err("精确旋转轮廓边数不足");
    }
    for index in 0..count {
        if (profile.edges[index].end - profile.edges[(index + 1) % count].start).length()
            > tolerance
        {
            return Err("精确旋转轮廓不连续");
        }
    }
    let start_vertices = profile
        .edges
        .iter()
        .map(|edge| topology.add_vertex(edge.start))
        .collect::<Vec<_>>();
    let end_vertices = if full {
        start_vertices.clone()
    } else {
        profile
            .edges
            .iter()
            .map(|edge| topology.add_vertex(rotate(edge.start, origin, axis, angle)))
            .collect()
    };
    let mut start_edges = Vec::new();
    let mut end_edges = Vec::new();
    let mut orbit_edges = Vec::new();
    let mut edge_directions = Vec::new();
    for index in 0..count {
        let next = (index + 1) % count;
        let item = &profile.edges[index];
        let start_direction = CanonicalEdgeDirection::from_profile(
            start_vertices[index],
            start_vertices[next],
            item.parameter_range,
        );
        let start = topology.add_edge(
            start_direction.start_vertex,
            start_direction.end_vertex,
            item.curve.clone(),
            start_direction.parameter_range,
        );
        start_edges.push(start);
        provenance.push(source(
            &item.source_name,
            "section_start_edge",
            RevolvedElement::Edge(start),
        ));
        let end = if full {
            start
        } else {
            let end_direction = CanonicalEdgeDirection::from_profile(
                end_vertices[index],
                end_vertices[next],
                item.parameter_range,
            );
            topology.add_edge(
                end_direction.start_vertex,
                end_direction.end_vertex,
                rotate_curve(&item.curve, origin, axis, angle),
                end_direction.parameter_range,
            )
        };
        end_edges.push(end);
        if !full {
            provenance.push(source(
                &item.source_name,
                "section_end_edge",
                RevolvedElement::Edge(end),
            ));
        }
        let point = item.start;
        let projection = origin + axis * (point - origin).dot(axis);
        let reference = point - projection;
        let radius = reference.length();
        let direction = unit(reference).unwrap_or_else(|| perpendicular(axis));
        let orbit = topology.add_edge(
            start_vertices[index],
            end_vertices[index],
            CurveGeometry::CircularArc {
                center: projection,
                normal: axis,
                reference_direction: direction,
                radius,
                start_angle: 0.0,
                end_angle: angle,
            },
            (0.0, angle),
        );
        if radius <= tolerance {
            topology.edges[orbit.0].degenerate = true;
        }
        orbit_edges.push(orbit);
        edge_directions.push(start_direction);
        provenance.push(source(
            &format!("{}@start", item.source_name),
            "orbit_edge",
            RevolvedElement::Edge(orbit),
        ));
    }
    let (start_loop, end_loop) = if full {
        (None, None)
    } else {
        let start_loop = topology.add_loop(is_outer);
        let end_loop = topology.add_loop(is_outer);
        for (edge, direction) in start_edges.iter().zip(&edge_directions).rev() {
            topology.loops[start_loop.0].add_edge(direction.against_profile(*edge));
        }
        for (edge, direction) in end_edges.iter().zip(&edge_directions) {
            topology.loops[end_loop.0].add_edge(direction.along_profile(*edge));
        }
        (Some(start_loop), Some(end_loop))
    };
    let mut side_faces = Vec::new();
    for index in 0..count {
        let next = (index + 1) % count;
        let item = &profile.edges[index];
        let direction = &edge_directions[index];
        if curve_on_axis(item, origin, axis, tolerance) {
            continue;
        }
        let side_loop = topology.add_loop(true);
        for edge in [
            direction.along_profile(start_edges[index]),
            OrientedEdge::forward(orbit_edges[next]),
            direction.against_profile(end_edges[index]),
            OrientedEdge::reversed(orbit_edges[index]),
        ] {
            topology.loops[side_loop.0].add_edge(edge);
        }
        let face = topology.add_face(
            SurfaceGeometry::CurveRevolution {
                profile: item.curve.clone(),
                profile_parameter_range: direction.parameter_range,
                axis_origin: origin,
                axis_direction: axis,
                start_angle: 0.0,
                end_angle: angle,
            },
            side_loop,
        );
        let range = direction.parameter_range;
        for (edge_index, edge_id, curve, parameter_range) in [
            (
                0,
                start_edges[index],
                parameter_line([range.0, 0.0], [range.1, 0.0], range),
                range,
            ),
            (
                1,
                orbit_edges[next],
                ParametricCurve2D::Line {
                    origin: [item.parameter_range.1, 0.0],
                    direction: [0.0, 1.0],
                },
                (0.0, angle),
            ),
            (
                2,
                end_edges[index],
                parameter_line([range.0, angle], [range.1, angle], range),
                range,
            ),
            (
                3,
                orbit_edges[index],
                ParametricCurve2D::Line {
                    origin: [item.parameter_range.0, 0.0],
                    direction: [0.0, 1.0],
                },
                (0.0, angle),
            ),
        ] {
            topology.add_pcurve(BRepPCurve {
                face_id: face,
                loop_id: side_loop,
                edge_index,
                edge_id,
                curve,
                parameter_range,
            });
        }
        if !is_outer {
            topology.faces[face.0].reverse_orientation();
        }
        side_faces.push(face);
        provenance.push(source(
            &item.source_name,
            "revolved_face",
            RevolvedElement::Face(face),
        ));
    }
    Ok(BuiltLoop {
        start_loop,
        end_loop,
        side_faces,
    })
}

fn parameter_line(
    start: [f32; 2],
    end: [f32; 2],
    parameter_range: (f32, f32),
) -> ParametricCurve2D {
    let scale = 1.0 / (parameter_range.1 - parameter_range.0);
    let direction = [(end[0] - start[0]) * scale, (end[1] - start[1]) * scale];
    ParametricCurve2D::Line {
        origin: [
            start[0] - direction[0] * parameter_range.0,
            start[1] - direction[1] * parameter_range.0,
        ],
        direction,
    }
}

fn validate_side(
    region: &ExactProfileRegion,
    origin: XYZ<f32>,
    radial: XYZ<f32>,
    tolerance: f32,
) -> Result<(), &'static str> {
    let mut min = f32::INFINITY;
    let mut max = f32::NEG_INFINITY;
    for edge in region
        .outer
        .edges
        .iter()
        .chain(region.holes.iter().flat_map(|value| value.edges.iter()))
    {
        for point in [edge.start, edge.end] {
            let side = (point - origin).dot(radial);
            min = min.min(side);
            max = max.max(side);
        }
    }
    if min < -tolerance && max > tolerance {
        Err("精确旋转区域跨越旋转轴")
    } else if min.abs().max(max.abs()) <= tolerance {
        Err("精确旋转区域位于旋转轴上")
    } else {
        Ok(())
    }
}
fn curve_on_axis(
    edge: &crate::ExactProfileEdge,
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    tolerance: f32,
) -> bool {
    [
        edge.start,
        curve_mid(&edge.curve, edge.parameter_range),
        edge.end,
    ]
    .iter()
    .all(|point| radial_distance(*point, origin, axis) <= tolerance)
}
fn curve_mid(curve: &CurveGeometry, range: (f32, f32)) -> XYZ<f32> {
    rcmg_topo::evaluate_curve(curve, (range.0 + range.1) * 0.5)
}
fn rotate_curve(
    curve: &CurveGeometry,
    origin: XYZ<f32>,
    axis: XYZ<f32>,
    angle: f32,
) -> CurveGeometry {
    match curve {
        CurveGeometry::Nurbs(value) => {
            CurveGeometry::Nurbs(value.transformed(|point| rotate(point, origin, axis, angle)))
        }
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: rotate(*start, origin, axis, angle),
            end: rotate(*end, origin, axis, angle),
        },
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: rotate(*center, origin, axis, angle),
            normal: rotate_vector(XYZ::new(0.0, 0.0, 1.0), axis, angle),
            reference_direction: rotate_vector(XYZ::new(1.0, 0.0, 0.0), axis, angle),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::CircularArc {
            center,
            normal,
            reference_direction,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::CircularArc {
            center: rotate(*center, origin, axis, angle),
            normal: rotate_vector(*normal, axis, angle),
            reference_direction: rotate_vector(*reference_direction, axis, angle),
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::SweepRail {
            law,
            profile_offset,
        } => CurveGeometry::SweepRail {
            law: law.clone(),
            profile_offset: *profile_offset,
        },
        CurveGeometry::LoftRail {
            section_points,
            closed,
            smooth,
        } => CurveGeometry::LoftRail {
            section_points: section_points
                .iter()
                .map(|point| rotate(*point, origin, axis, angle))
                .collect(),
            closed: *closed,
            smooth: *smooth,
        },
    }
}
fn source(name: &str, role: &str, element: RevolvedElement) -> RevolvedProvenance {
    RevolvedProvenance {
        source_name: name.to_string(),
        role: role.to_string(),
        element,
    }
}
fn radial_distance(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>) -> f32 {
    let value = point - origin;
    (value - axis * value.dot(axis)).length()
}
fn rotate(point: XYZ<f32>, origin: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    origin + rotate_vector(point - origin, axis, angle)
}
fn rotate_vector(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    value * angle.cos()
        + axis.cross(value) * angle.sin()
        + axis * value.dot(axis) * (1.0 - angle.cos())
}
fn perpendicular(axis: XYZ<f32>) -> XYZ<f32> {
    unit(axis.cross(if axis.x.abs() < 0.8 {
        XYZ::new(1.0, 0.0, 0.0)
    } else {
        XYZ::new(0.0, 1.0, 0.0)
    }))
    .unwrap_or(XYZ::new(0.0, 0.0, 1.0))
}
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let size = value.length();
    (size > 1.0e-12).then(|| value / size)
}
