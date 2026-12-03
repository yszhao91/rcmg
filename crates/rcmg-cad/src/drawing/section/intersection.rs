//! 剖切平面构造与修剪解析交线投影。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeOrientation, FaceId, FaceOrientation, OrientedEdge,
    SurfaceGeometry,
};

use crate::{
    ExactFacePairIntersectionOptions, ExactIntersectionCurve3, ExactIntersectionTrimOptions,
    intersect_analytic_face_pair, populate_planar_face_pcurves,
};

use super::{DrawingSectionError, DrawingSectionOptions};

#[derive(Debug, Clone, Copy)]
pub(super) struct SectionFrame {
    origin: XYZ<f32>,
    right: XYZ<f32>,
    up: XYZ<f32>,
}

pub(super) struct SectionBoundary {
    pub face_id: FaceId,
    pub points: Vec<[f32; 2]>,
}

#[derive(Debug, Clone, Copy)]
struct CurveSampleInterval {
    start: f32,
    start_point: XYZ<f32>,
    end: f32,
    end_point: XYZ<f32>,
    depth: u8,
}

struct ProjectedCurveSampler<'a> {
    curve: &'a ExactIntersectionCurve3,
    frame: SectionFrame,
    scale: f32,
    tolerance: f32,
}

pub(super) fn validate_and_frame(
    topology: &BRepTopology,
    options: DrawingSectionOptions,
) -> Result<SectionFrame, DrawingSectionError> {
    if topology.vertices.is_empty() || topology.faces.is_empty() {
        return Err(DrawingSectionError::InvalidTopology(
            "模型没有可剖切的顶点或面",
        ));
    }
    if !finite(options.origin) || !finite(options.normal) || !finite(options.up_direction) {
        return Err(DrawingSectionError::InvalidOptions(
            "剖切标架包含非有限坐标",
        ));
    }
    if !options.scale.is_finite()
        || options.scale <= 0.0
        || !options.chord_tolerance.is_finite()
        || options.chord_tolerance <= 0.0
        || !options.geometric_tolerance.is_finite()
        || options.geometric_tolerance <= 0.0
        || !options.hatch_spacing.is_finite()
        || options.hatch_spacing <= 0.0
        || !options.hatch_angle_radians.is_finite()
    {
        return Err(DrawingSectionError::InvalidOptions(
            "比例、容差或剖面线参数非法",
        ));
    }
    let normal = unit(options.normal).ok_or(DrawingSectionError::InvalidOptions("剖切法向退化"))?;
    let up_hint = options.up_direction - normal * options.up_direction.dot(normal);
    let up = unit(up_hint).ok_or(DrawingSectionError::InvalidOptions("向上方向与法向共线"))?;
    let right =
        unit(normal.cross(up)).ok_or(DrawingSectionError::InvalidOptions("剖切标架退化"))?;
    Ok(SectionFrame {
        origin: options.origin,
        right,
        up,
    })
}

pub(super) fn section_boundaries(
    topology: &BRepTopology,
    options: DrawingSectionOptions,
    frame: SectionFrame,
) -> Result<Vec<SectionBoundary>, DrawingSectionError> {
    let (plane, plane_face) = finite_plane(topology, frame, options.geometric_tolerance)?;
    let mut result = Vec::new();
    let pair_options = ExactFacePairIntersectionOptions {
        geometric_tolerance: options.geometric_tolerance,
        trim: ExactIntersectionTrimOptions {
            geometric_tolerance: options.geometric_tolerance,
            parameter_tolerance: options.geometric_tolerance,
            ..Default::default()
        },
        ..Default::default()
    };
    for face in &topology.faces {
        let intersection =
            intersect_analytic_face_pair(topology, face.id, &plane, plane_face, pair_options)
                .map_err(|error| DrawingSectionError::Intersection {
                    face_index: face.id.0,
                    error,
                })?;
        for segment in intersection.curves {
            let points = sample_projected(
                &segment.curve,
                segment.interval.start,
                segment.interval.end,
                frame,
                options.scale,
                options.chord_tolerance,
            );
            if points.len() >= 2 {
                result.push(SectionBoundary {
                    face_id: face.id,
                    points,
                });
            }
        }
    }
    Ok(result)
}

fn finite_plane(
    topology: &BRepTopology,
    frame: SectionFrame,
    tolerance: f32,
) -> Result<(BRepTopology, FaceId), DrawingSectionError> {
    let span = topology
        .vertices
        .iter()
        .map(|vertex| (vertex.point - frame.origin).length())
        .fold(0.0_f32, f32::max)
        .max(1.0)
        + tolerance * 16.0;
    let corners = [
        frame.origin - frame.right * span - frame.up * span,
        frame.origin + frame.right * span - frame.up * span,
        frame.origin + frame.right * span + frame.up * span,
        frame.origin - frame.right * span + frame.up * span,
    ];
    let mut plane = BRepTopology::new();
    let vertices = corners.map(|point| plane.add_vertex(point));
    let loop_id = plane.add_loop(true);
    for index in 0..4 {
        let next = (index + 1) % 4;
        let edge_id = plane.add_edge(
            vertices[index],
            vertices[next],
            CurveGeometry::Line {
                start: corners[index],
                end: corners[next],
            },
            (0.0, 1.0),
        );
        plane.loops[loop_id.0].edges.push(OrientedEdge {
            edge_id,
            orientation: EdgeOrientation::Forward,
        });
    }
    let face_id = plane.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(frame.origin, frame.right, frame.up)),
        loop_id,
    );
    plane.faces[face_id.0].orientation = FaceOrientation::Forward;
    populate_planar_face_pcurves(
        &mut plane,
        face_id,
        frame.origin,
        frame.right,
        frame.up,
        tolerance,
    )
    .map_err(|_| DrawingSectionError::PlaneConstruction)?;
    Ok((plane, face_id))
}

fn sample_projected(
    curve: &ExactIntersectionCurve3,
    start: f32,
    end: f32,
    frame: SectionFrame,
    scale: f32,
    tolerance: f32,
) -> Vec<[f32; 2]> {
    let start_point = curve.evaluate(start);
    let end_point = curve.evaluate(end);
    let mut points = alloc::vec![project(start_point, frame, scale)];
    let sampler = ProjectedCurveSampler {
        curve,
        frame,
        scale,
        tolerance,
    };
    subdivide(
        &sampler,
        CurveSampleInterval {
            start,
            start_point,
            end,
            end_point,
            depth: 0,
        },
        &mut points,
    );
    points
}

fn subdivide(
    sampler: &ProjectedCurveSampler<'_>,
    interval: CurveSampleInterval,
    output: &mut Vec<[f32; 2]>,
) {
    let CurveSampleInterval {
        start,
        start_point,
        end,
        end_point,
        depth,
    } = interval;
    let first_quarter = start * 0.75 + end * 0.25;
    let middle = (start + end) * 0.5;
    let third_quarter = start * 0.25 + end * 0.75;
    let first_quarter_point = sampler.curve.evaluate(first_quarter);
    let middle_point = sampler.curve.evaluate(middle);
    let third_quarter_point = sampler.curve.evaluate(third_quarter);
    let deviation = point_segment_distance(first_quarter_point, start_point, end_point)
        .max(point_segment_distance(middle_point, start_point, end_point))
        .max(point_segment_distance(
            third_quarter_point,
            start_point,
            end_point,
        ));
    if depth < 18 && deviation > sampler.tolerance {
        subdivide(
            sampler,
            CurveSampleInterval {
                start,
                start_point,
                end: middle,
                end_point: middle_point,
                depth: depth + 1,
            },
            output,
        );
        subdivide(
            sampler,
            CurveSampleInterval {
                start: middle,
                start_point: middle_point,
                end,
                end_point,
                depth: depth + 1,
            },
            output,
        );
    } else {
        output.push(project(end_point, sampler.frame, sampler.scale));
    }
}

fn project(point: XYZ<f32>, frame: SectionFrame, scale: f32) -> [f32; 2] {
    let delta = point - frame.origin;
    [delta.dot(frame.right) * scale, delta.dot(frame.up) * scale]
}

fn point_segment_distance(point: XYZ<f32>, start: XYZ<f32>, end: XYZ<f32>) -> f32 {
    let direction = end - start;
    let length_squared = direction.dot(direction);
    if length_squared <= 1.0e-20 {
        return (point - start).length();
    }
    let parameter = ((point - start).dot(direction) / length_squared).clamp(0.0, 1.0);
    (point - (start + direction * parameter)).length()
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-12).then(|| value / length)
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
