//! B-Rep 正投影和隐藏线消除。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, EdgeId, FaceId, TessellationOptions, tessellate_brep, tessellate_edge,
};

use super::projection_clip::{clip_polyline, clip_triangle};
use super::types::{
    DrawingLineKind, DrawingLineSource, DrawingLineVisibility, DrawingProjectedEdge,
    DrawingProjectedView, DrawingProjectionError, DrawingProjectionHalfSpace,
    DrawingProjectionOptions, DrawingViewBounds,
};

type ProjectedPoint = ([f32; 2], f32);
type ProjectedTriangle = (FaceId, [ProjectedPoint; 3]);

/// 可复用的工程图正交投影基架。
///
/// 基架在构造时完成视向、向上方向、比例和容差校验，适合孔表、PMI、
/// 坐标尺寸等批量点投影场景，避免每个点重复归一化视图坐标系。
#[derive(Debug, Clone, Copy)]
pub struct DrawingProjectionFrame {
    right: XYZ<f32>,
    up: XYZ<f32>,
    forward: XYZ<f32>,
    scale: f32,
}

impl DrawingProjectionFrame {
    /// 根据投影选项建立正交投影坐标系。
    pub fn new(options: DrawingProjectionOptions) -> Result<Self, DrawingProjectionError> {
        if !options.scale.is_finite() || options.scale <= 0.0 {
            return Err(DrawingProjectionError::InvalidOptions("比例必须是正有限数"));
        }
        if !options.chord_tolerance.is_finite()
            || options.chord_tolerance <= 0.0
            || !options.depth_tolerance.is_finite()
            || options.depth_tolerance <= 0.0
        {
            return Err(DrawingProjectionError::InvalidOptions(
                "投影容差必须是正有限数",
            ));
        }
        let forward = normalized(options.view_direction)
            .ok_or(DrawingProjectionError::InvalidOptions("视向退化"))?;
        let right = normalized(options.up_direction.cross(forward))
            .ok_or(DrawingProjectionError::InvalidOptions("向上方向与视向平行"))?;
        let up = forward.cross(right);
        Ok(Self {
            right,
            up,
            forward,
            scale: options.scale,
        })
    }

    /// 将三维点投影为图纸坐标，并返回沿视线方向的深度。
    pub fn project(&self, point: XYZ<f32>) -> ([f32; 2], f32) {
        (
            [
                point.dot(self.right) * self.scale,
                point.dot(self.up) * self.scale,
            ],
            point.dot(self.forward),
        )
    }
}

/// 使用与工程图边线完全相同的正交视图基架投影单个模型空间点。
///
/// 返回值依次为图纸平面坐标和沿视向的深度。调用方可用平面坐标生成
/// 坐标尺寸、孔表与 PMI，也可用深度执行遮挡或前后关系判断。
pub fn project_orthographic_point(
    point: XYZ<f32>,
    options: DrawingProjectionOptions,
) -> Result<([f32; 2], f32), DrawingProjectionError> {
    Ok(DrawingProjectionFrame::new(options)?.project(point))
}

/// 从精确 B-Rep 生成带稳定源边和隐藏线分类的正投影视图。
pub fn project_orthographic_view(
    topology: &BRepTopology,
    options: DrawingProjectionOptions,
) -> Result<DrawingProjectedView, DrawingProjectionError> {
    project_view(topology, options, None)
}

/// 在模型空间裁掉指定半空间后生成正投影和隐藏线分类。
pub fn project_orthographic_half_space_view(
    topology: &BRepTopology,
    options: DrawingProjectionOptions,
    mut half_space: DrawingProjectionHalfSpace,
) -> Result<DrawingProjectedView, DrawingProjectionError> {
    half_space.normal = normalized(half_space.normal)
        .ok_or(DrawingProjectionError::InvalidOptions("半空间法向退化"))?;
    project_view(topology, options, Some(half_space))
}

fn project_view(
    topology: &BRepTopology,
    options: DrawingProjectionOptions,
    half_space: Option<DrawingProjectionHalfSpace>,
) -> Result<DrawingProjectedView, DrawingProjectionError> {
    let frame = DrawingProjectionFrame::new(options)?;
    let tessellation_options = TessellationOptions {
        chord_tolerance: options.chord_tolerance,
        max_curve_depth: 14,
    };
    let surface_mesh = tessellate_brep(topology, tessellation_options)
        .map_err(DrawingProjectionError::Tessellation)?;
    let mut projected_triangles = Vec::new();
    for (indices, face) in surface_mesh
        .triangles
        .iter()
        .zip(&surface_mesh.triangle_faces)
    {
        let triangle = indices.map(|index| surface_mesh.vertices[index]);
        let clipped = match half_space {
            Some(value) => clip_triangle(triangle, value, options.depth_tolerance),
            None => alloc::vec![triangle],
        };
        projected_triangles.extend(
            clipped
                .into_iter()
                .map(|points| (*face, points.map(|point| frame.project(point)))),
        );
    }
    let mut edges = Vec::new();
    for edge in &topology.edges {
        let polyline = tessellate_edge(topology, edge.id, tessellation_options)
            .map_err(DrawingProjectionError::Tessellation)?;
        let adjacent = adjacent_faces(topology, edge.id)?;
        let runs = match half_space {
            Some(value) => clip_polyline(&polyline, value, options.depth_tolerance),
            None => alloc::vec![polyline],
        };
        for run in runs {
            append_visibility_runs(
                &mut edges,
                edge.id,
                &run,
                &adjacent,
                &projected_triangles,
                &frame,
                options,
            );
        }
    }
    let bounds = bounds(&edges);
    Ok(DrawingProjectedView { edges, bounds })
}

fn append_visibility_runs(
    output: &mut Vec<DrawingProjectedEdge>,
    edge_id: EdgeId,
    polyline: &[XYZ<f32>],
    adjacent_faces: &[FaceId],
    triangles: &[ProjectedTriangle],
    frame: &DrawingProjectionFrame,
    options: DrawingProjectionOptions,
) {
    let mut current: Option<DrawingProjectedEdge> = None;
    for pair in polyline.windows(2) {
        let midpoint = (pair[0] + pair[1]) * 0.5;
        let (point_2d, depth) = frame.project(midpoint);
        let visibility = if occluded(
            point_2d,
            depth,
            adjacent_faces,
            triangles,
            options.depth_tolerance,
        ) {
            DrawingLineVisibility::Hidden
        } else {
            DrawingLineVisibility::Visible
        };
        if visibility == DrawingLineVisibility::Hidden && !options.include_hidden {
            if let Some(run) = current.take() {
                output.push(run);
            }
            continue;
        }
        let first = frame.project(pair[0]).0;
        let second = frame.project(pair[1]).0;
        match current.as_mut() {
            Some(run) if run.visibility == visibility => run.points.push(second),
            _ => {
                if let Some(run) = current.take() {
                    output.push(run);
                }
                current = Some(DrawingProjectedEdge {
                    source: DrawingLineSource::TopologyEdge(edge_id),
                    kind: DrawingLineKind::Model,
                    visibility,
                    points: alloc::vec![first, second],
                });
            }
        }
    }
    if let Some(run) = current {
        output.push(run);
    }
}

fn occluded(
    point: [f32; 2],
    depth: f32,
    adjacent_faces: &[FaceId],
    triangles: &[ProjectedTriangle],
    tolerance: f32,
) -> bool {
    triangles.iter().any(|(face, triangle)| {
        if adjacent_faces.contains(face) {
            return false;
        }
        barycentric(point, triangle).is_some_and(|weights| {
            let triangle_depth = triangle[0].1 * weights[0]
                + triangle[1].1 * weights[1]
                + triangle[2].1 * weights[2];
            triangle_depth < depth - tolerance
        })
    })
}

fn barycentric(point: [f32; 2], triangle: &[ProjectedPoint; 3]) -> Option<[f32; 3]> {
    let a = triangle[0].0;
    let b = triangle[1].0;
    let c = triangle[2].0;
    let denominator = cross(subtract(b, a), subtract(c, a));
    if denominator.abs() <= 1.0e-12 {
        return None;
    }
    let first = cross(subtract(b, point), subtract(c, point)) / denominator;
    let second = cross(subtract(c, point), subtract(a, point)) / denominator;
    let third = 1.0 - first - second;
    (first >= -1.0e-6 && second >= -1.0e-6 && third >= -1.0e-6).then_some([first, second, third])
}

fn adjacent_faces(
    topology: &BRepTopology,
    edge_id: EdgeId,
) -> Result<Vec<FaceId>, DrawingProjectionError> {
    let mut result = Vec::new();
    for face in &topology.faces {
        let loops = core::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied());
        for loop_id in loops {
            let loop_item =
                topology
                    .loops
                    .get(loop_id.0)
                    .ok_or(DrawingProjectionError::InvalidTopology(
                        "面引用了不存在的环",
                    ))?;
            if loop_item.edges.iter().any(|edge| edge.edge_id == edge_id) {
                result.push(face.id);
                break;
            }
        }
    }
    Ok(result)
}

fn bounds(edges: &[DrawingProjectedEdge]) -> Option<DrawingViewBounds> {
    let mut points = edges.iter().flat_map(|edge| edge.points.iter().copied());
    let first = points.next()?;
    let mut minimum = first;
    let mut maximum = first;
    for point in points {
        minimum[0] = minimum[0].min(point[0]);
        minimum[1] = minimum[1].min(point[1]);
        maximum[0] = maximum[0].max(point[0]);
        maximum[1] = maximum[1].max(point[1]);
    }
    Some(DrawingViewBounds { minimum, maximum })
}

fn normalized(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length > 1.0e-12 && length.is_finite()).then(|| value / length)
}

fn subtract(first: [f32; 2], second: [f32; 2]) -> [f32; 2] {
    [first[0] - second[0], first[1] - second[1]]
}

fn cross(first: [f32; 2], second: [f32; 2]) -> f32 {
    first[0] * second[1] - first[1] * second[0]
}
