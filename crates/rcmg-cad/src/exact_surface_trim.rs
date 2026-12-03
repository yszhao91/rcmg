//! 基于显式 pcurve 区域的精确曲面裁剪。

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
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceId, OrientedEdge,
    PCurveDomainOptions, ParameterFaceLocation, ParametricCurve2D, ShellId, SurfaceGeometry,
    VertexId,
};

use crate::exact_surface_differential::evaluate_surface_point;

/// 曲面裁剪布尔语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceTrimMode {
    /// 以一个显式区域完全替换原裁剪域。
    KeepRegion,
    /// 保留原裁剪域并把每个显式外环作为新孔洞切除。
    RemoveRegions,
}

/// 一个参数域区域。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactSurfaceTrimRegion {
    /// 区域的外环。
    pub outer: Vec<[f32; 2]>,
    /// 区域的内环集合。
    pub holes: Vec<Vec<[f32; 2]>>,
}

/// 曲面裁剪求值参数。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceTrimOptions {
    /// 几何计算容差。
    pub tolerance: f32,
    /// 自适应细分的最大深度。
    pub max_depth: u8,
}

/// 曲面裁剪结果元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceTrimElement {
    /// 边子形状或结果元素。
    Edge(EdgeId),
    /// 面子形状或结果元素。
    Face(FaceId),
    /// 壳子形状、抽壳特征或结果元素。
    Shell(ShellId),
}

/// 曲面裁剪稳定来源。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceTrimProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: ExactSurfaceTrimElement,
}

/// 曲面裁剪结果。
#[derive(Debug, Clone)]
pub struct ExactSurfaceTrimResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<ExactSurfaceTrimProvenance>,
}

/// 曲面裁剪失败类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceTrimError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 引用的面不存在。
    MissingFace,
    /// 源面的参数域无效。
    InvalidSourceDomain,
    /// 裁剪环无效。
    InvalidLoop,
    /// 裁剪环发生自交。
    SelfIntersection,
    /// 裁剪区域之间发生非法相交。
    RegionIntersection,
    /// 裁剪区域超出源面参数域。
    RegionOutsideSource,
    /// 待移除区域无效。
    InvalidRemoveRegion,
    /// 曲面求值失败。
    SurfaceEvaluation,
    /// 数值误差未达到指定容差。
    ToleranceNotMet,
    /// 操作缺少所需拓扑。
    MissingTopology,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl core::fmt::Display for ExactSurfaceTrimError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "曲面裁剪输入无效",
            Self::MissingFace => "曲面裁剪目标面不存在",
            Self::InvalidSourceDomain => "目标面 p-curve 参数域无效",
            Self::InvalidLoop => "裁剪环退化、非有限或孔洞不在外环内部",
            Self::SelfIntersection => "裁剪环存在自交",
            Self::RegionIntersection => "裁剪区域之间存在相交或重叠",
            Self::RegionOutsideSource => "裁剪区域越过目标面的现有边界",
            Self::InvalidRemoveRegion => "切除模式只接受不带孔的独立区域",
            Self::SurfaceEvaluation => "裁剪边界曲面求值失败",
            Self::ToleranceNotMet => "裁剪三维边在递归预算内未达到弦高容差",
            Self::MissingTopology => "目标面的拓扑引用不完整",
            Self::InvalidResult => "曲面裁剪结果拓扑无效",
        })
    }
}

/// 使用显式参数域区域裁剪单个精确面。
pub fn trim_face_by_regions(
    source_name: &str,
    source: &BRepTopology,
    face_id: FaceId,
    mode: ExactSurfaceTrimMode,
    regions: &[ExactSurfaceTrimRegion],
    options: ExactSurfaceTrimOptions,
) -> Result<ExactSurfaceTrimResult, ExactSurfaceTrimError> {
    if source.validate().is_err()
        || source_name.trim().is_empty()
        || regions.is_empty()
        || !options.tolerance.is_finite()
        || options.tolerance <= 0.0
        || mode == ExactSurfaceTrimMode::KeepRegion && regions.len() != 1
    {
        return Err(ExactSurfaceTrimError::InvalidInput);
    }
    let face = source
        .get_face(face_id)
        .cloned()
        .ok_or(ExactSurfaceTrimError::MissingFace)?;
    let domain = crate::exact_face_preparation::prepare_tessellated_face_domain(
        source,
        face_id,
        PCurveDomainOptions {
            tolerance: 1.0e-6,
            max_depth: 16,
        },
    )
        .map_err(|_| ExactSurfaceTrimError::InvalidSourceDomain)?;
    validate_regions(regions, mode, &domain, options.tolerance)?;

    let mut state = TrimState {
        source_name,
        source,
        source_face: face_id,
        surface: face.surface.clone(),
        options,
        topology: BRepTopology::new(),
        provenance: Vec::new(),
        vertices: BTreeMap::new(),
        source_vertices: BTreeMap::new(),
        source_edges: BTreeMap::new(),
    };
    let result_face = FaceId(0);
    let (outer, inners) = match mode {
        ExactSurfaceTrimMode::KeepRegion => {
            let region = &regions[0];
            let outer =
                state.build_parameter_loop(result_face, &region.outer, true, "trim_outer")?;
            let holes = region
                .holes
                .iter()
                .enumerate()
                .map(|(index, points)| {
                    state.build_parameter_loop(
                        result_face,
                        points,
                        false,
                        &format!("trim_hole_{index}"),
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            (outer, holes)
        }
        ExactSurfaceTrimMode::RemoveRegions => {
            let outer = state.copy_source_loop(result_face, face.outer_loop, true)?;
            let mut holes = face
                .inner_loops
                .iter()
                .map(|loop_id| state.copy_source_loop(result_face, *loop_id, false))
                .collect::<Result<Vec<_>, _>>()?;
            for (index, region) in regions.iter().enumerate() {
                holes.push(state.build_parameter_loop(
                    result_face,
                    &region.outer,
                    false,
                    &format!("removed_region_{index}"),
                )?);
            }
            (outer, holes)
        }
    };
    let face_result = state.topology.add_face(face.surface, outer);
    state.topology.faces[face_result.0].inner_loops = inners;
    state.topology.faces[face_result.0].orientation = face.orientation;
    let shell = state.topology.add_shell(false);
    state.topology.shells[shell.0].add_face(face_result);
    state.provenance.push(ExactSurfaceTrimProvenance {
        source_name: format!("{source_name}/face/{}", face_id.0),
        role: "trimmed_face".to_string(),
        element: ExactSurfaceTrimElement::Face(face_result),
    });
    state.provenance.push(ExactSurfaceTrimProvenance {
        source_name: format!("{source_name}/face/{}", face_id.0),
        role: "trimmed_shell".to_string(),
        element: ExactSurfaceTrimElement::Shell(shell),
    });
    state
        .topology
        .validate()
        .map_err(|_| ExactSurfaceTrimError::InvalidResult)?;
    Ok(ExactSurfaceTrimResult {
        topology: state.topology,
        provenance: state.provenance,
    })
}

struct TrimState<'a> {
    source_name: &'a str,
    source: &'a BRepTopology,
    source_face: FaceId,
    surface: SurfaceGeometry,
    options: ExactSurfaceTrimOptions,
    topology: BRepTopology,
    provenance: Vec<ExactSurfaceTrimProvenance>,
    vertices: BTreeMap<[i64; 3], VertexId>,
    source_vertices: BTreeMap<usize, VertexId>,
    source_edges: BTreeMap<usize, EdgeId>,
}

impl TrimState<'_> {
    fn build_parameter_loop(
        &mut self,
        result_face: FaceId,
        points: &[[f32; 2]],
        outer: bool,
        role: &str,
    ) -> Result<rcmg_topo::LoopId, ExactSurfaceTrimError> {
        let points = oriented_points(points, outer);
        let loop_id = self.topology.add_loop(outer);
        for index in 0..points.len() {
            let start_uv = points[index];
            let end_uv = points[(index + 1) % points.len()];
            let samples = sample_segment(&self.surface, start_uv, end_uv, self.options)?;
            let start = intern_vertex(
                &mut self.topology,
                &mut self.vertices,
                samples[0].1,
                self.options.tolerance,
            );
            let end = intern_vertex(
                &mut self.topology,
                &mut self.vertices,
                samples[samples.len() - 1].1,
                self.options.tolerance,
            );
            let count = samples.len();
            let edge = self.topology.add_edge(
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
            self.topology.edges[edge.0].degenerate = start == end;
            self.topology.loops[loop_id.0].add_edge(OrientedEdge::forward(edge));
            self.topology.add_pcurve(BRepPCurve {
                face_id: result_face,
                loop_id,
                edge_index: index,
                edge_id: edge,
                curve: ParametricCurve2D::Line {
                    origin: start_uv,
                    direction: [end_uv[0] - start_uv[0], end_uv[1] - start_uv[1]],
                },
                parameter_range: (0.0, 1.0),
            });
            self.provenance.push(ExactSurfaceTrimProvenance {
                source_name: format!("{}/{role}/edge/{index}", self.source_name),
                role: role.to_string(),
                element: ExactSurfaceTrimElement::Edge(edge),
            });
        }
        Ok(loop_id)
    }

    fn copy_source_loop(
        &mut self,
        result_face: FaceId,
        source_loop_id: rcmg_topo::LoopId,
        outer: bool,
    ) -> Result<rcmg_topo::LoopId, ExactSurfaceTrimError> {
        let source_loop = self
            .source
            .get_loop(source_loop_id)
            .cloned()
            .ok_or(ExactSurfaceTrimError::MissingTopology)?;
        let loop_id = self.topology.add_loop(outer);
        for (edge_index, oriented) in source_loop.edges.iter().enumerate() {
            let pcurve = self
                .source
                .pcurve(self.source_face, source_loop_id, edge_index)
                .cloned()
                .ok_or(ExactSurfaceTrimError::MissingTopology)?;
            let edge = if let Some(edge) = self.source_edges.get(&oriented.edge_id.0) {
                *edge
            } else {
                let source_edge = self
                    .source
                    .get_edge(oriented.edge_id)
                    .cloned()
                    .ok_or(ExactSurfaceTrimError::MissingTopology)?;
                let start = copy_source_vertex(
                    self.source,
                    &mut self.topology,
                    &mut self.source_vertices,
                    source_edge.start_vertex,
                )?;
                let end = copy_source_vertex(
                    self.source,
                    &mut self.topology,
                    &mut self.source_vertices,
                    source_edge.end_vertex,
                )?;
                let edge = self.topology.add_edge(
                    start,
                    end,
                    source_edge.curve,
                    source_edge.parameter_range,
                );
                self.topology.edges[edge.0].degenerate = source_edge.degenerate;
                self.source_edges.insert(oriented.edge_id.0, edge);
                self.provenance.push(ExactSurfaceTrimProvenance {
                    source_name: format!(
                        "{}/face/{}/edge/{}",
                        self.source_name, self.source_face.0, oriented.edge_id.0,
                    ),
                    role: if outer {
                        "retained_outer_boundary"
                    } else {
                        "retained_inner_boundary"
                    }
                    .to_string(),
                    element: ExactSurfaceTrimElement::Edge(edge),
                });
                edge
            };
            self.topology.loops[loop_id.0].add_edge(match oriented.orientation {
                EdgeOrientation::Forward => OrientedEdge::forward(edge),
                EdgeOrientation::Reversed => OrientedEdge::reversed(edge),
            });
            self.topology.add_pcurve(BRepPCurve {
                face_id: result_face,
                loop_id,
                edge_index,
                edge_id: edge,
                curve: pcurve.curve,
                parameter_range: pcurve.parameter_range,
            });
        }
        Ok(loop_id)
    }
}

fn validate_regions(
    regions: &[ExactSurfaceTrimRegion],
    mode: ExactSurfaceTrimMode,
    domain: &rcmg_topo::TessellatedParameterFace,
    tolerance: f32,
) -> Result<(), ExactSurfaceTrimError> {
    for region in regions {
        validate_loop(&region.outer, tolerance)?;
        if mode == ExactSurfaceTrimMode::RemoveRegions && !region.holes.is_empty() {
            return Err(ExactSurfaceTrimError::InvalidRemoveRegion);
        }
        for hole in &region.holes {
            validate_loop(hole, tolerance)?;
            if !point_in_polygon(hole[0], &region.outer) || loops_intersect(hole, &region.outer) {
                return Err(ExactSurfaceTrimError::InvalidLoop);
            }
        }
        for first in 0..region.holes.len() {
            for second in first + 1..region.holes.len() {
                if loops_intersect(&region.holes[first], &region.holes[second])
                    || point_in_polygon(region.holes[first][0], &region.holes[second])
                    || point_in_polygon(region.holes[second][0], &region.holes[first])
                {
                    return Err(ExactSurfaceTrimError::RegionIntersection);
                }
            }
        }
        for loop_points in core::iter::once(&region.outer).chain(region.holes.iter()) {
            if loop_points
                .iter()
                .any(|point| domain.classify(*point) == ParameterFaceLocation::Outside)
                || loop_points.iter().enumerate().any(|(index, point)| {
                    !domain
                        .segment_crossings(
                            *point,
                            loop_points[(index + 1) % loop_points.len()],
                            0.0,
                        )
                        .is_empty()
                })
            {
                return Err(ExactSurfaceTrimError::RegionOutsideSource);
            }
        }
    }
    for first in 0..regions.len() {
        for second in first + 1..regions.len() {
            if loops_intersect(&regions[first].outer, &regions[second].outer)
                || point_in_polygon(regions[first].outer[0], &regions[second].outer)
                || point_in_polygon(regions[second].outer[0], &regions[first].outer)
            {
                return Err(ExactSurfaceTrimError::RegionIntersection);
            }
        }
    }
    Ok(())
}

fn validate_loop(points: &[[f32; 2]], tolerance: f32) -> Result<(), ExactSurfaceTrimError> {
    if points.len() < 3
        || points.iter().flatten().any(|value| !value.is_finite())
        || signed_area(points).abs() <= tolerance * tolerance
    {
        return Err(ExactSurfaceTrimError::InvalidLoop);
    }
    if loops_self_intersect(points) {
        return Err(ExactSurfaceTrimError::SelfIntersection);
    }
    Ok(())
}

fn oriented_points(points: &[[f32; 2]], outer: bool) -> Vec<[f32; 2]> {
    let mut result = points.to_vec();
    if (signed_area(&result) > 0.0) != outer {
        result.reverse();
    }
    result
}

fn loops_self_intersect(points: &[[f32; 2]]) -> bool {
    (0..points.len()).any(|first| {
        ((first + 2)..points.len()).any(|second| {
            !(first == 0 && second + 1 == points.len())
                && segments_intersect(
                    points[first],
                    points[(first + 1) % points.len()],
                    points[second],
                    points[(second + 1) % points.len()],
                )
        })
    })
}

fn loops_intersect(first: &[[f32; 2]], second: &[[f32; 2]]) -> bool {
    (0..first.len()).any(|a| {
        (0..second.len()).any(|b| {
            segments_intersect(
                first[a],
                first[(a + 1) % first.len()],
                second[b],
                second[(b + 1) % second.len()],
            )
        })
    })
}

fn segments_intersect(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let orient = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let values = [
        orient(a, b, c),
        orient(a, b, d),
        orient(c, d, a),
        orient(c, d, b),
    ];
    let epsilon = 1.0e-7;
    if values[0] * values[1] < -epsilon && values[2] * values[3] < -epsilon {
        return true;
    }
    (values[0].abs() <= epsilon && on_segment(a, b, c, epsilon))
        || (values[1].abs() <= epsilon && on_segment(a, b, d, epsilon))
        || (values[2].abs() <= epsilon && on_segment(c, d, a, epsilon))
        || (values[3].abs() <= epsilon && on_segment(c, d, b, epsilon))
}

fn on_segment(a: [f32; 2], b: [f32; 2], point: [f32; 2], tolerance: f32) -> bool {
    point[0] >= a[0].min(b[0]) - tolerance
        && point[0] <= a[0].max(b[0]) + tolerance
        && point[1] >= a[1].min(b[1]) - tolerance
        && point[1] <= a[1].max(b[1]) + tolerance
}

fn point_in_polygon(point: [f32; 2], polygon: &[[f32; 2]]) -> bool {
    let mut inside = false;
    let mut previous = polygon.len() - 1;
    for index in 0..polygon.len() {
        let a = polygon[index];
        let b = polygon[previous];
        if (a[1] > point[1]) != (b[1] > point[1])
            && point[0] < (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0]
        {
            inside = !inside;
        }
        previous = index;
    }
    inside
}

fn signed_area(points: &[[f32; 2]]) -> f32 {
    (0..points.len())
        .map(|index| {
            let next = (index + 1) % points.len();
            points[index][0] * points[next][1] - points[next][0] * points[index][1]
        })
        .sum::<f32>()
        * 0.5
}

fn sample_segment(
    surface: &SurfaceGeometry,
    start_uv: [f32; 2],
    end_uv: [f32; 2],
    options: ExactSurfaceTrimOptions,
) -> Result<Vec<(f32, XYZ<f32>)>, ExactSurfaceTrimError> {
    let start = evaluate(surface, start_uv)?;
    let end = evaluate(surface, end_uv)?;
    let mut output = vec![(0.0, start)];
    sample_interval(
        SurfaceTrimSampleContext {
            surface,
            start_uv,
            end_uv,
            options,
        },
        SurfaceTrimSampleInterval {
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
struct SurfaceTrimSampleContext<'a> {
    surface: &'a SurfaceGeometry,
    start_uv: [f32; 2],
    end_uv: [f32; 2],
    options: ExactSurfaceTrimOptions,
}

#[derive(Debug, Clone, Copy)]
struct SurfaceTrimSampleInterval {
    start_t: f32,
    end_t: f32,
    start: XYZ<f32>,
    end: XYZ<f32>,
    depth: u8,
}

fn sample_interval(
    context: SurfaceTrimSampleContext<'_>,
    interval: SurfaceTrimSampleInterval,
    output: &mut Vec<(f32, XYZ<f32>)>,
) -> Result<(), ExactSurfaceTrimError> {
    let SurfaceTrimSampleContext {
        surface,
        start_uv,
        end_uv,
        options,
    } = context;
    let SurfaceTrimSampleInterval {
        start_t,
        end_t,
        start,
        end,
        depth,
    } = interval;
    let middle_t = (start_t + end_t) * 0.5;
    let uv = [
        start_uv[0] + (end_uv[0] - start_uv[0]) * middle_t,
        start_uv[1] + (end_uv[1] - start_uv[1]) * middle_t,
    ];
    let middle = evaluate(surface, uv)?;
    let chord = XYZ::new(
        (start.x + end.x) * 0.5,
        (start.y + end.y) * 0.5,
        (start.z + end.z) * 0.5,
    );
    if (middle - chord).length() > options.tolerance {
        if depth >= options.max_depth {
            return Err(ExactSurfaceTrimError::ToleranceNotMet);
        }
        sample_interval(
            context,
            SurfaceTrimSampleInterval {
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
            SurfaceTrimSampleInterval {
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

fn evaluate(surface: &SurfaceGeometry, uv: [f32; 2]) -> Result<XYZ<f32>, ExactSurfaceTrimError> {
    evaluate_surface_point(surface, uv).map_err(|_| ExactSurfaceTrimError::SurfaceEvaluation)
}

fn copy_source_vertex(
    source: &BRepTopology,
    target: &mut BRepTopology,
    vertices: &mut BTreeMap<usize, VertexId>,
    source_id: VertexId,
) -> Result<VertexId, ExactSurfaceTrimError> {
    if let Some(vertex) = vertices.get(&source_id.0) {
        return Ok(*vertex);
    }
    let source_vertex = source
        .get_vertex(source_id)
        .ok_or(ExactSurfaceTrimError::MissingTopology)?;
    let vertex = target.add_vertex(source_vertex.point);
    target.vertices[vertex.0].tolerance = source_vertex.tolerance;
    vertices.insert(source_id.0, vertex);
    Ok(vertex)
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
