//! 将裁剪面恢复到显式或自然矩形参数域。

use alloc::{
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, FaceId, FaceOrientation, OrientedEdge,
    ParametricCurve2D, ShellId, SurfaceGeometry, VertexId,
};

use crate::exact_surface_differential::evaluate_surface_point;

/// 外边界反裁剪参数。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceOuterUntrimOptions {
    /// `None` 表示由曲面 Provider 推导自然参数域。
    pub parameter_bounds: Option<[f32; 4]>,
    /// 几何计算容差。
    pub tolerance: f32,
    /// 自适应细分的最大深度。
    pub max_depth: u8,
}

/// 外边界反裁剪结果元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceOuterUntrimElement {
    /// 边子形状或结果元素。
    Edge(EdgeId),
    /// 面子形状或结果元素。
    Face(FaceId),
    /// 壳子形状、抽壳特征或结果元素。
    Shell(ShellId),
}

/// 外边界反裁剪稳定来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceOuterUntrimProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: ExactSurfaceOuterUntrimElement,
}

/// 外边界反裁剪结果。
#[derive(Debug, Clone)]
pub struct ExactSurfaceOuterUntrimResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<ExactSurfaceOuterUntrimProvenance>,
}

/// 外边界反裁剪错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceOuterUntrimError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 引用的面不存在。
    MissingFace,
    /// 曲面没有可用的自然参数边界。
    NaturalBoundsUnavailable,
    /// 曲面求值失败。
    SurfaceEvaluation,
    /// 数值误差未达到指定容差。
    ToleranceNotMet,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl core::fmt::Display for ExactSurfaceOuterUntrimError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "外边界反裁剪输入无效",
            Self::MissingFace => "反裁剪来源面不存在",
            Self::NaturalBoundsUnavailable => "该曲面没有有限自然参数域，必须显式提供 UV 边界",
            Self::SurfaceEvaluation => "反裁剪边界曲面求值失败",
            Self::ToleranceNotMet => "反裁剪边界在递归预算内未达到弦高容差",
            Self::InvalidResult => "外边界反裁剪结果拓扑无效",
        })
    }
}

/// 将所选面恢复为完整矩形参数域，并移除全部原裁剪环。
pub fn restore_outer_bounds(
    source_name: &str,
    source: &BRepTopology,
    faces: &[FaceId],
    options: ExactSurfaceOuterUntrimOptions,
) -> Result<ExactSurfaceOuterUntrimResult, ExactSurfaceOuterUntrimError> {
    if source.validate().is_err()
        || source_name.trim().is_empty()
        || faces.is_empty()
        || !options.tolerance.is_finite()
        || options.tolerance <= 0.0
        || options
            .parameter_bounds
            .is_some_and(|bounds| !valid_bounds(bounds))
    {
        return Err(ExactSurfaceOuterUntrimError::InvalidInput);
    }
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    for source_face_id in faces {
        let source_face = source
            .get_face(*source_face_id)
            .cloned()
            .ok_or(ExactSurfaceOuterUntrimError::MissingFace)?;
        let bounds = options
            .parameter_bounds
            .or_else(|| natural_parameter_bounds(&source_face.surface))
            .ok_or(ExactSurfaceOuterUntrimError::NaturalBoundsUnavailable)?;
        build_face(
            RestoredFaceRequest {
                source_name,
                source_face_id: *source_face_id,
                surface: source_face.surface,
                orientation: source_face.orientation,
                bounds,
                options,
            },
            &mut topology,
            &mut provenance,
        )?;
    }
    topology
        .validate()
        .map_err(|_| ExactSurfaceOuterUntrimError::InvalidResult)?;
    Ok(ExactSurfaceOuterUntrimResult {
        topology,
        provenance,
    })
}

/// 返回有有限自然矩形域的曲面参数范围 `[u0,u1,v0,v1]`。
pub fn natural_parameter_bounds(surface: &SurfaceGeometry) -> Option<[f32; 4]> {
    match surface {
        SurfaceGeometry::Offset { base, .. } => natural_parameter_bounds(base),
        SurfaceGeometry::Nurbs(value) => {
            let u_count = value.control_points.len();
            let v_count = value.control_points.first()?.len();
            Some([
                *value.u_knots.get(value.u_degree)?,
                *value.u_knots.get(u_count)?,
                *value.v_knots.get(value.v_degree)?,
                *value.v_knots.get(v_count)?,
            ])
            .filter(|bounds| valid_bounds(*bounds))
        }
        SurfaceGeometry::Sphere(_) => Some([
            0.0,
            core::f32::consts::TAU,
            -core::f32::consts::FRAC_PI_2,
            core::f32::consts::FRAC_PI_2,
        ]),
        SurfaceGeometry::Torus(_) => {
            Some([0.0, core::f32::consts::TAU, 0.0, core::f32::consts::TAU])
        }
        SurfaceGeometry::CurveExtrusion { profile, .. } => {
            curve_parameter_range(profile).map(|range| [range.0, range.1, 0.0, 1.0])
        }
        SurfaceGeometry::CurveRevolution {
            profile_parameter_range,
            start_angle,
            end_angle,
            ..
        } => Some([
            profile_parameter_range.0,
            profile_parameter_range.1,
            *start_angle,
            *end_angle,
        ])
        .filter(|bounds| valid_bounds(*bounds)),
        SurfaceGeometry::CurveSweep {
            profile_parameter_range,
            law,
            ..
        } => Some([
            profile_parameter_range.0,
            profile_parameter_range.1,
            law.path_parameter_range.0,
            law.path_parameter_range.1,
        ])
        .filter(|bounds| valid_bounds(*bounds)),
        SurfaceGeometry::CurveLoft { .. } => Some([0.0, 1.0, 0.0, 1.0]),
        _ => None,
    }
}

struct RestoredFaceRequest<'a> {
    source_name: &'a str,
    source_face_id: FaceId,
    surface: SurfaceGeometry,
    orientation: FaceOrientation,
    bounds: [f32; 4],
    options: ExactSurfaceOuterUntrimOptions,
}

fn build_face(
    request: RestoredFaceRequest<'_>,
    topology: &mut BRepTopology,
    provenance: &mut Vec<ExactSurfaceOuterUntrimProvenance>,
) -> Result<(), ExactSurfaceOuterUntrimError> {
    let RestoredFaceRequest {
        source_name,
        source_face_id,
        surface,
        orientation,
        bounds,
        options,
    } = request;
    let face_id = FaceId(topology.faces.len());
    let loop_id = topology.add_loop(true);
    let corners = [
        [bounds[0], bounds[2]],
        [bounds[1], bounds[2]],
        [bounds[1], bounds[3]],
        [bounds[0], bounds[3]],
    ];
    let mut vertices = BTreeMap::new();
    for index in 0..4 {
        let start_uv = corners[index];
        let end_uv = corners[(index + 1) % 4];
        let samples = sample_isoparametric_edge(&surface, start_uv, end_uv, options)?;
        let start = intern_vertex(topology, &mut vertices, samples[0].1, options.tolerance);
        let end = intern_vertex(
            topology,
            &mut vertices,
            samples[samples.len() - 1].1,
            options.tolerance,
        );
        let count = samples.len();
        let edge = topology.add_edge(
            start,
            end,
            CurveGeometry::Nurbs(NurbsCurve::new(
                samples.iter().map(|item| item.1).collect(),
                vec![1.0; count],
                linear_knots(&samples.iter().map(|item| item.0).collect::<Vec<_>>()),
                1,
            )),
            (0.0, 1.0),
        );
        topology.edges[edge.0].degenerate = start == end;
        topology.loops[loop_id.0].add_edge(OrientedEdge::forward(edge));
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index: index,
            edge_id: edge,
            curve: ParametricCurve2D::Line {
                origin: start_uv,
                direction: [end_uv[0] - start_uv[0], end_uv[1] - start_uv[1]],
            },
            parameter_range: (0.0, 1.0),
        });
        provenance.push(ExactSurfaceOuterUntrimProvenance {
            source_name: format!(
                "{source_name}/face/{}/natural-edge/{index}",
                source_face_id.0
            ),
            role: "restored_outer_boundary".to_string(),
            element: ExactSurfaceOuterUntrimElement::Edge(edge),
        });
    }
    let face = topology.add_face(surface, loop_id);
    topology.faces[face.0].orientation = orientation;
    let shell = topology.add_shell(false);
    topology.shells[shell.0].add_face(face);
    let source = format!("{source_name}/face/{}", source_face_id.0);
    provenance.push(ExactSurfaceOuterUntrimProvenance {
        source_name: source.clone(),
        role: "restored_face".to_string(),
        element: ExactSurfaceOuterUntrimElement::Face(face),
    });
    provenance.push(ExactSurfaceOuterUntrimProvenance {
        source_name: source,
        role: "restored_shell".to_string(),
        element: ExactSurfaceOuterUntrimElement::Shell(shell),
    });
    Ok(())
}

fn sample_isoparametric_edge(
    surface: &SurfaceGeometry,
    start_uv: [f32; 2],
    end_uv: [f32; 2],
    options: ExactSurfaceOuterUntrimOptions,
) -> Result<Vec<(f32, XYZ<f32>)>, ExactSurfaceOuterUntrimError> {
    let start = evaluate(surface, start_uv)?;
    let end = evaluate(surface, end_uv)?;
    let mut output = vec![(0.0, start)];
    sample_interval(
        OuterUntrimSampleContext {
            surface,
            start_uv,
            end_uv,
            options,
        },
        OuterUntrimSampleInterval {
            start_t: 0.0,
            end_t: 1.0,
            start,
            end,
            depth: 0,
        },
        &mut output,
    )?;
    Ok(output)
}

#[derive(Debug, Clone, Copy)]
struct OuterUntrimSampleContext<'a> {
    surface: &'a SurfaceGeometry,
    start_uv: [f32; 2],
    end_uv: [f32; 2],
    options: ExactSurfaceOuterUntrimOptions,
}

#[derive(Debug, Clone, Copy)]
struct OuterUntrimSampleInterval {
    start_t: f32,
    end_t: f32,
    start: XYZ<f32>,
    end: XYZ<f32>,
    depth: u8,
}

fn sample_interval(
    context: OuterUntrimSampleContext<'_>,
    interval: OuterUntrimSampleInterval,
    output: &mut Vec<(f32, XYZ<f32>)>,
) -> Result<(), ExactSurfaceOuterUntrimError> {
    let OuterUntrimSampleContext {
        surface,
        start_uv,
        end_uv,
        options,
    } = context;
    let OuterUntrimSampleInterval {
        start_t,
        end_t,
        start,
        end,
        depth,
    } = interval;
    let middle_t = (start_t + end_t) * 0.5;
    let uv = interpolate_uv(start_uv, end_uv, middle_t);
    let middle = evaluate(surface, uv)?;
    let chord = XYZ::new(
        (start.x + end.x) * 0.5,
        (start.y + end.y) * 0.5,
        (start.z + end.z) * 0.5,
    );
    if (middle - chord).length() > options.tolerance {
        if depth >= options.max_depth {
            return Err(ExactSurfaceOuterUntrimError::ToleranceNotMet);
        }
        sample_interval(
            context,
            OuterUntrimSampleInterval {
                start_t,
                end_t: middle_t,
                start,
                end: middle,
                depth: depth + 1,
            },
            output,
        )?;
        sample_interval(
            context,
            OuterUntrimSampleInterval {
                start_t: middle_t,
                end_t,
                start: middle,
                end,
                depth: depth + 1,
            },
            output,
        )?;
    } else {
        output.push((end_t, end));
    }
    Ok(())
}

fn evaluate(
    surface: &SurfaceGeometry,
    uv: [f32; 2],
) -> Result<XYZ<f32>, ExactSurfaceOuterUntrimError> {
    evaluate_surface_point(surface, uv).map_err(|_| ExactSurfaceOuterUntrimError::SurfaceEvaluation)
}

fn curve_parameter_range(curve: &CurveGeometry) -> Option<(f32, f32)> {
    match curve {
        CurveGeometry::Nurbs(value) => Some(value.parameter_range()),
        CurveGeometry::Line { .. } => Some((0.0, 1.0)),
        CurveGeometry::Arc {
            start_angle,
            end_angle,
            ..
        }
        | CurveGeometry::CircularArc {
            start_angle,
            end_angle,
            ..
        } => Some((*start_angle, *end_angle)),
        CurveGeometry::SweepRail { law, .. } => Some(law.path_parameter_range),
        CurveGeometry::LoftRail { .. } => Some((0.0, 1.0)),
    }
}

fn intern_vertex(
    topology: &mut BRepTopology,
    vertices: &mut BTreeMap<[i64; 3], VertexId>,
    point: XYZ<f32>,
    tolerance: f32,
) -> VertexId {
    let key = [
        (point.x / tolerance).round() as i64,
        (point.y / tolerance).round() as i64,
        (point.z / tolerance).round() as i64,
    ];
    *vertices
        .entry(key)
        .or_insert_with(|| topology.add_vertex(point))
}

fn linear_knots(parameters: &[f32]) -> Vec<f32> {
    let mut knots = Vec::with_capacity(parameters.len() + 2);
    knots.push(parameters[0]);
    knots.extend_from_slice(parameters);
    knots.push(parameters[parameters.len() - 1]);
    knots
}

fn interpolate_uv(start: [f32; 2], end: [f32; 2], t: f32) -> [f32; 2] {
    [
        start[0] + (end[0] - start[0]) * t,
        start[1] + (end[1] - start[1]) * t,
    ]
}

fn valid_bounds(bounds: [f32; 4]) -> bool {
    bounds.iter().all(|value| value.is_finite()) && bounds[1] > bounds[0] && bounds[3] > bounds[2]
}
