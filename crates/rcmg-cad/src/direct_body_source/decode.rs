//! 持久稳定表到原公共BRep的适配；不重排用户稳定身份。

use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepEdge, BRepFace, BRepLoop, BRepPCurve, BRepShell, BRepSolid, BRepTopology, BRepVertex,
    CurveGeometry, EdgeId, EdgeOrientation, FaceId, FaceOrientation, LoopId, OrientedEdge,
    ParametricCurve2D, ShellId, SurfaceGeometry, VertexId,
};

use super::{DirectBodySourceError as Error, index, types::*, validate};
use validate::xyz;

impl DirectBodySource {
    /// 解码并验证当前来源；返回的稠密位置只在此结果内有效。
    pub fn to_brep(&self) -> Result<DecodedDirectBody, Error> {
        let (topology, index) = raw_tables(self)?;
        let ownership = super::roots::decode(self, &topology, &index)?;
        let native_parameters = super::native_parameters::decode(self, &topology, &index)?;
        Ok(DecodedDirectBody {
            topology,
            index,
            roots: ownership.roots().to_vec(),
            native_parameters,
        })
    }
}

/// 仅作者编辑装配使用：投影表引用但不授予几何/根合法性；必须随后原codec完整验证。
pub(super) fn raw_tables(
    source: &DirectBodySource,
) -> Result<(BRepTopology, DirectBodyIndex), Error> {
    super::native_parameters::preflight(source)?;
    validate::tolerance(source.tolerance)?;
    let index = index::build(source)?;
    let curves = super::analytic::validate_encoding(source, &index)?;
    use DirectBodyElementKind::*;
    let get = |id: &str, kind| index::locate(&index, id, kind);
    let mut topology = BRepTopology {
        vertices: source
            .vertices
            .iter()
            .enumerate()
            .map(|(at, vertex)| BRepVertex {
                id: VertexId(at),
                point: xyz(vertex.position),
                tolerance: vertex.tolerance,
            })
            .collect(),
        edges: source
            .edges
            .iter()
            .enumerate()
            .map(|(at, edge)| {
                Ok(BRepEdge {
                    id: EdgeId(at),
                    start_vertex: VertexId(get(&edge.start_vertex, Vertex)?),
                    end_vertex: VertexId(get(&edge.end_vertex, Vertex)?),
                    curve: match &edge.geometry {
                        DirectBodyEdgeGeometry::Line(line) => CurveGeometry::Line {
                            start: xyz(line.start),
                            end: xyz(line.end),
                        },
                        DirectBodyEdgeGeometry::CircularArc { curve_id } => {
                            super::analytic::decode_curve(
                                curves
                                    .get(curve_id.as_str())
                                    .ok_or_else(|| Error::MissingReference(curve_id.clone()))?,
                            )?
                        }
                    },
                    parameter_range: (edge.parameter_range[0], edge.parameter_range[1]),
                    degenerate: edge.degenerate,
                })
            })
            .collect::<Result<_, Error>>()?,
        loops: source
            .loops
            .iter()
            .enumerate()
            .map(|(at, item)| {
                Ok(BRepLoop {
                    id: LoopId(at),
                    is_outer: item.is_outer,
                    edges: item
                        .edges
                        .iter()
                        .map(|edge| {
                            Ok(OrientedEdge {
                                edge_id: EdgeId(get(&edge.edge_id, Edge)?),
                                orientation: if edge.reversed {
                                    EdgeOrientation::Reversed
                                } else {
                                    EdgeOrientation::Forward
                                },
                            })
                        })
                        .collect::<Result<_, Error>>()?,
                })
            })
            .collect::<Result<_, Error>>()?,
        faces: source
            .faces
            .iter()
            .enumerate()
            .map(|(at, face)| {
                Ok(BRepFace {
                    id: FaceId(at),
                    surface: match &face.surface {
                        DirectBodyFaceSurface::Plane(plane) => {
                            SurfaceGeometry::Plane(PlaneSurface {
                                origin: xyz(plane.origin),
                                u_axis: xyz(plane.u_axis),
                                v_axis: xyz(plane.v_axis),
                            })
                        }
                        DirectBodyFaceSurface::CurveExtrusion {
                            curve_id,
                            direction,
                        } => SurfaceGeometry::CurveExtrusion {
                            profile: super::analytic::decode_curve(
                                curves
                                    .get(curve_id.as_str())
                                    .ok_or_else(|| Error::MissingReference(curve_id.clone()))?,
                            )?,
                            direction: xyz(*direction),
                        },
                    },
                    outer_loop: LoopId(get(&face.outer_loop, Loop)?),
                    inner_loops: face
                        .inner_loops
                        .iter()
                        .map(|id| get(id, Loop).map(LoopId))
                        .collect::<Result<_, Error>>()?,
                    orientation: if face.reversed {
                        FaceOrientation::Reversed
                    } else {
                        FaceOrientation::Forward
                    },
                })
            })
            .collect::<Result<_, Error>>()?,
        shells: source
            .shells
            .iter()
            .enumerate()
            .map(|(at, shell)| {
                Ok(BRepShell {
                    id: ShellId(at),
                    faces: shell
                        .faces
                        .iter()
                        .map(|id| get(id, Face).map(FaceId))
                        .collect::<Result<_, Error>>()?,
                    closed: shell.closed,
                })
            })
            .collect::<Result<_, Error>>()?,
        solids: source
            .solids
            .iter()
            .map(|solid| {
                Ok(BRepSolid {
                    outer_shell: ShellId(get(&solid.outer_shell, Shell)?),
                    inner_shells: solid
                        .inner_shells
                        .iter()
                        .map(|id| get(id, Shell).map(ShellId))
                        .collect::<Result<_, Error>>()?,
                })
            })
            .collect::<Result<_, Error>>()?,
        pcurves: alloc::vec::Vec::new(),
    };
    for curve in &source.pcurves {
        let face_id = FaceId(get(&curve.face_id, Face)?);
        let edge_id = EdgeId(get(&curve.edge_id, Edge)?);
        let parameter_range = (curve.parameter_range[0], curve.parameter_range[1]);
        let geometry = match curve.geometry {
            DirectBodyPCurveGeometry::Line { origin, direction } => {
                ParametricCurve2D::Line { origin, direction }
            }
            DirectBodyPCurveGeometry::NativePlanarProjection => {
                let SurfaceGeometry::Plane(plane) = topology.faces[face_id.0].surface else {
                    return Err(Error::UnsupportedGeometry("解析投影只接受原生Plane"));
                };
                let edge = &topology.edges[edge_id.0];
                if parameter_range != edge.parameter_range {
                    return Err(Error::InvalidTopology("解析投影必须保同边完整原生裁剪参数"));
                }
                crate::exact_planar_pcurve::project_planar_curve(
                    &edge.curve,
                    edge.parameter_range,
                    plane,
                    source.tolerance,
                )
                .map_err(Error::PlanarCoordinates)?
            }
        };
        topology.pcurves.push(BRepPCurve {
            face_id,
            loop_id: LoopId(get(&curve.loop_id, Loop)?),
            edge_id,
            edge_index: curve.edge_index,
            curve: geometry,
            parameter_range,
        });
    }
    Ok((topology, index))
}
