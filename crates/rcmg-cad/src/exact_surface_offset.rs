//! 裁剪曲面的独立法向偏移。

use alloc::{
    boxed::Box,
    collections::BTreeMap,
    format,
    string::{String, ToString},
    vec,
    vec::Vec,
};
use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_topo::{
    BRepPCurve, BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceId, FaceOrientation,
    LoopId, OrientedEdge, ShellId, SurfaceGeometry, VertexId,
};

mod sampling;
use sampling::sample_boundary;

#[cfg(test)]
#[path = "exact_surface_offset/tests.rs"]
mod tests;

/// 偏移结果中的拓扑元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactSurfaceOffsetElement {
    /// 边子形状或结果元素。
    Edge(EdgeId),
    /// 面子形状或结果元素。
    Face(FaceId),
    /// 壳子形状、抽壳特征或结果元素。
    Shell(ShellId),
}

/// 偏移结果的来源记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSurfaceOffsetProvenance {
    /// 来源输入的稳定名称。
    pub source_name: String,
    /// 元素在操作结果中的语义角色。
    pub role: String,
    /// 来源记录所指向的结果元素。
    pub element: ExactSurfaceOffsetElement,
}

/// 独立曲面偏移参数。
#[derive(Debug, Clone, Copy)]
pub struct ExactSurfaceOffsetOptions {
    /// 求得的空间距离。
    pub distance: f32,
    /// 几何计算容差。
    pub tolerance: f32,
    /// 自适应细分的最大深度。
    pub max_depth: u8,
}

/// 独立曲面偏移结果。
#[derive(Debug, Clone)]
pub struct ExactSurfaceOffsetResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果拓扑的稳定来源记录。
    pub provenance: Vec<ExactSurfaceOffsetProvenance>,
}

/// 独立曲面偏移失败类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactSurfaceOffsetError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 引用的面不存在。
    MissingFace,
    /// 引用的环不存在。
    MissingLoop,
    /// 引用的边不存在。
    MissingEdge,
    /// 有向边缺少参数曲线。
    MissingPCurve,
    /// 曲面求值失败。
    SurfaceEvaluation,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl core::fmt::Display for ExactSurfaceOffsetError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "曲面偏移输入无效",
            Self::MissingFace => "偏移来源面不存在",
            Self::MissingLoop => "偏移来源环不存在",
            Self::MissingEdge => "偏移来源边不存在",
            Self::MissingPCurve => "偏移来源面缺少 p-curve",
            Self::SurfaceEvaluation => "偏移曲面求值失败",
            Self::InvalidResult => "偏移结果拓扑无效",
        })
    }
}

/// 将选中的裁剪面分别偏移为独立开放壳。
pub fn offset_brep_faces(
    source_name: &str,
    source: &BRepTopology,
    faces: &[FaceId],
    options: ExactSurfaceOffsetOptions,
) -> Result<ExactSurfaceOffsetResult, ExactSurfaceOffsetError> {
    if source.validate().is_err()
        || faces.is_empty()
        || !options.distance.is_finite()
        || options.distance.abs() <= f32::EPSILON
        || !options.tolerance.is_finite()
        || options.tolerance <= 0.0
    {
        return Err(ExactSurfaceOffsetError::InvalidInput);
    }
    let mut state = OffsetState::new(source_name, source, options);
    for face in faces {
        state.copy_face(*face)?;
    }
    state
        .topology
        .validate()
        .map_err(|_| ExactSurfaceOffsetError::InvalidResult)?;
    Ok(ExactSurfaceOffsetResult {
        topology: state.topology,
        provenance: state.provenance,
    })
}

struct OffsetState<'a> {
    source_name: &'a str,
    source: &'a BRepTopology,
    options: ExactSurfaceOffsetOptions,
    topology: BRepTopology,
    provenance: Vec<ExactSurfaceOffsetProvenance>,
}

impl<'a> OffsetState<'a> {
    fn new(
        source_name: &'a str,
        source: &'a BRepTopology,
        options: ExactSurfaceOffsetOptions,
    ) -> Self {
        Self {
            source_name,
            source,
            options,
            topology: BRepTopology::new(),
            provenance: Vec::new(),
        }
    }

    fn copy_face(&mut self, source_face_id: FaceId) -> Result<(), ExactSurfaceOffsetError> {
        let source_face = self
            .source
            .get_face(source_face_id)
            .cloned()
            .ok_or(ExactSurfaceOffsetError::MissingFace)?;
        let distance = match source_face.orientation {
            FaceOrientation::Forward => self.options.distance,
            FaceOrientation::Reversed => -self.options.distance,
        };
        let support = SurfaceGeometry::Offset {
            base: Box::new(source_face.surface.clone()),
            distance,
        };
        let result_face_id = FaceId(self.topology.faces.len());
        let mut vertices = BTreeMap::new();
        let mut edges = BTreeMap::new();
        let outer = self.copy_loop(
            source_face_id,
            source_face.outer_loop,
            result_face_id,
            &support,
            &mut vertices,
            &mut edges,
        )?;
        let inners = source_face
            .inner_loops
            .iter()
            .map(|loop_id| {
                self.copy_loop(
                    source_face_id,
                    *loop_id,
                    result_face_id,
                    &support,
                    &mut vertices,
                    &mut edges,
                )
            })
            .collect::<Result<Vec<_>, _>>()?;
        let face = self.topology.add_face(support, outer);
        self.topology.faces[face.0].inner_loops = inners;
        self.topology.faces[face.0].orientation = source_face.orientation;
        let shell = self.topology.add_shell(false);
        self.topology.shells[shell.0].add_face(face);
        self.provenance.push(ExactSurfaceOffsetProvenance {
            source_name: format!("{}/face/{}", self.source_name, source_face_id.0),
            role: "offset_face".to_string(),
            element: ExactSurfaceOffsetElement::Face(face),
        });
        self.provenance.push(ExactSurfaceOffsetProvenance {
            source_name: format!("{}/face/{}", self.source_name, source_face_id.0),
            role: "offset_shell".to_string(),
            element: ExactSurfaceOffsetElement::Shell(shell),
        });
        Ok(())
    }

    fn copy_loop(
        &mut self,
        source_face_id: FaceId,
        source_loop_id: LoopId,
        result_face_id: FaceId,
        support: &SurfaceGeometry,
        vertices: &mut BTreeMap<[i64; 3], VertexId>,
        edges: &mut BTreeMap<usize, EdgeId>,
    ) -> Result<LoopId, ExactSurfaceOffsetError> {
        let source_loop = self
            .source
            .get_loop(source_loop_id)
            .ok_or(ExactSurfaceOffsetError::MissingLoop)?;
        let result_loop = self.topology.add_loop(source_loop.is_outer);
        for (edge_index, oriented) in source_loop.edges.iter().enumerate() {
            let pcurve = self
                .source
                .pcurve(source_face_id, source_loop_id, edge_index)
                .ok_or(ExactSurfaceOffsetError::MissingPCurve)?;
            let result_edge = if let Some(edge) = edges.get(&oriented.edge_id.0) {
                *edge
            } else {
                let source_edge = self
                    .source
                    .get_edge(oriented.edge_id)
                    .ok_or(ExactSurfaceOffsetError::MissingEdge)?;
                let (start, end, curve) = if let Some(direction) = planar_offset_vector(support)
                    && let Some(curve) = translate_planar_curve(&source_edge.curve, direction)
                {
                    let start_point = self.source.vertices[source_edge.start_vertex.0].point;
                    let end_point = self.source.vertices[source_edge.end_vertex.0].point;
                    (
                        intern_vertex(
                            &mut self.topology,
                            vertices,
                            start_point + direction,
                            self.options.tolerance,
                        ),
                        intern_vertex(
                            &mut self.topology,
                            vertices,
                            end_point + direction,
                            self.options.tolerance,
                        ),
                        curve,
                    )
                } else {
                    let samples = sample_boundary(
                        support,
                        &pcurve.curve,
                        pcurve.parameter_range,
                        self.options,
                    )?;
                    let start = intern_vertex(
                        &mut self.topology,
                        vertices,
                        samples[0].1,
                        self.options.tolerance,
                    );
                    let end = intern_vertex(
                        &mut self.topology,
                        vertices,
                        samples[samples.len() - 1].1,
                        self.options.tolerance,
                    );
                    let parameters = samples.iter().map(|item| item.0).collect::<Vec<_>>();
                    let points = samples.iter().map(|item| item.1).collect::<Vec<_>>();
                    let count = points.len();
                    (
                        start,
                        end,
                        CurveGeometry::Nurbs(NurbsCurve::new(
                            points,
                            vec![1.0; count],
                            linear_knots(&parameters),
                            1,
                        )),
                    )
                };
                let edge = self
                    .topology
                    .add_edge(start, end, curve, pcurve.parameter_range);
                self.topology.edges[edge.0].degenerate = source_edge.degenerate;
                edges.insert(oriented.edge_id.0, edge);
                self.provenance.push(ExactSurfaceOffsetProvenance {
                    source_name: format!(
                        "{}/face/{}/edge/{}",
                        self.source_name, source_face_id.0, oriented.edge_id.0
                    ),
                    role: "offset_boundary".to_string(),
                    element: ExactSurfaceOffsetElement::Edge(edge),
                });
                edge
            };
            let next = match oriented.orientation {
                EdgeOrientation::Forward => OrientedEdge::forward(result_edge),
                EdgeOrientation::Reversed => OrientedEdge::reversed(result_edge),
            };
            self.topology.loops[result_loop.0].add_edge(next);
            self.topology.add_pcurve(BRepPCurve {
                face_id: result_face_id,
                loop_id: result_loop,
                edge_index,
                edge_id: result_edge,
                curve: pcurve.curve.clone(),
                parameter_range: pcurve.parameter_range,
            });
        }
        Ok(result_loop)
    }
}

fn planar_offset_vector(support: &SurfaceGeometry) -> Option<XYZ<f32>> {
    let SurfaceGeometry::Offset { base, distance } = support else {
        return None;
    };
    let SurfaceGeometry::Plane(plane) = base.as_ref() else {
        return None;
    };
    let normal = plane.u_axis.cross(plane.v_axis);
    let length = normal.length();
    (length.is_finite() && length > f32::EPSILON && distance.is_finite())
        .then_some(normal / length * *distance)
}

fn translate_planar_curve(curve: &CurveGeometry, direction: XYZ<f32>) -> Option<CurveGeometry> {
    Some(match curve {
        CurveGeometry::Line { start, end } => CurveGeometry::Line {
            start: *start + direction,
            end: *end + direction,
        },
        CurveGeometry::Arc {
            center,
            radius,
            start_angle,
            end_angle,
        } => CurveGeometry::Arc {
            center: *center + direction,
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
            center: *center + direction,
            normal: *normal,
            reference_direction: *reference_direction,
            radius: *radius,
            start_angle: *start_angle,
            end_angle: *end_angle,
        },
        CurveGeometry::Nurbs(curve) => CurveGeometry::Nurbs(NurbsCurve::new(
            curve
                .control_points()
                .iter()
                .map(|point| *point + direction)
                .collect(),
            curve.weights().to_vec(),
            curve.knots().to_vec(),
            curve.degree(),
        )),
        CurveGeometry::SweepRail { .. } | CurveGeometry::LoftRail { .. } => return None,
    })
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
