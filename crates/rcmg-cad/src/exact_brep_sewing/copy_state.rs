//! B-Rep 缝合中的拓扑复制、候选边复用与 p-curve 迁移。

extern crate alloc;

use alloc::{collections::BTreeMap, format, string::ToString, vec, vec::Vec};
use rcmg_topo::{
    BRepPCurve, BRepTopology, EdgeId, EdgeOrientation, FaceId, LoopId, OrientedEdge, VertexId,
};

use super::{
    BRepSewingEdgeMap, BRepSewingElement, BRepSewingInputMap, BRepSewingProvenance,
    ExactBRepSewingError, ExactBRepSewingInput, pcurve_migration, vertex_weld,
};

mod curve_equivalence;
mod edges;
use curve_equivalence::{equivalent_edge, matching_direction};

pub(super) struct CopyState<P: rcmg_mesh::PolygonBoundaryPolicy> {
    pub(super) topology: BRepTopology,
    pub(super) input_maps: Vec<BRepSewingInputMap>,
    seams: super::seams::SeamPlan,
    boundary: core::marker::PhantomData<P>,
    tolerance: f32,
    edge_candidates: BTreeMap<(usize, usize), Vec<EdgeId>>,
    pub(super) provenance: Vec<BRepSewingProvenance>,
}

impl<P: rcmg_mesh::PolygonBoundaryPolicy> CopyState<P> {
    pub(super) fn new(tolerance: f32, seams: super::seams::SeamPlan) -> Self {
        Self {
            topology: BRepTopology::new(),
            input_maps: Vec::new(),
            seams,
            boundary: core::marker::PhantomData,
            tolerance,
            edge_candidates: BTreeMap::new(),
            provenance: Vec::new(),
        }
    }

    pub(super) fn copy_input(
        &mut self,
        input: &ExactBRepSewingInput<'_>,
    ) -> Result<BRepSewingInputMap, ExactBRepSewingError> {
        let mut vertex_map = BTreeMap::new();
        let mut edge_map = BTreeMap::new();
        let mut loops = Vec::new();
        let mut faces = Vec::new();
        for source_face_id in &input.faces {
            let source_face = input
                .topology
                .faces
                .get(source_face_id.0)
                .ok_or(ExactBRepSewingError::InvalidReference)?;
            let (outer, outer_pcurves) = self.copy_loop(
                input.topology,
                *source_face_id,
                source_face.outer_loop,
                &mut vertex_map,
                &mut edge_map,
            )?;
            loops.push((source_face.outer_loop, outer));
            let mut inner = Vec::new();
            let mut pending = vec![outer_pcurves];
            for loop_id in &source_face.inner_loops {
                let (copied, pcurves) = self.copy_loop(
                    input.topology,
                    *source_face_id,
                    *loop_id,
                    &mut vertex_map,
                    &mut edge_map,
                )?;
                loops.push((*loop_id, copied));
                inner.push(copied);
                pending.push(pcurves);
            }
            let face = self.topology.add_face(source_face.surface.clone(), outer);
            faces.push((*source_face_id, face));
            self.topology.faces[face.0].inner_loops = inner;
            self.topology.faces[face.0].orientation = source_face.orientation;
            for pcurves in pending {
                for pending in pcurves {
                    self.topology.add_pcurve(BRepPCurve {
                        face_id: face,
                        loop_id: pending.loop_id,
                        edge_index: pending.edge_index,
                        edge_id: pending.edge_id,
                        curve: pending.curve,
                        parameter_range: pending.parameter_range,
                    });
                }
            }
            self.provenance.push(BRepSewingProvenance {
                source_name: format!("{}/face/{}", input.source_name, source_face_id.0),
                role: "sewn_face".to_string(),
                element: BRepSewingElement::Face(face),
            });
        }
        Ok(BRepSewingInputMap {
            source_name: input.source_name.into(),
            vertices: vertex_map
                .into_iter()
                .map(|(source, target)| (VertexId(source), target))
                .collect(),
            edges: edge_map
                .into_iter()
                .map(|(source, (target, same_parameter_direction))| {
                    (
                        EdgeId(source),
                        BRepSewingEdgeMap {
                            target,
                            same_parameter_direction,
                            source_range: input.topology.edges[source].parameter_range,
                            target_range: self.topology.edges[target.0].parameter_range,
                        },
                    )
                })
                .collect(),
            loops,
            faces,
        })
    }

    fn copy_loop(
        &mut self,
        source: &BRepTopology,
        source_face: FaceId,
        source_loop: LoopId,
        vertices: &mut BTreeMap<usize, VertexId>,
        edges: &mut BTreeMap<usize, (EdgeId, bool)>,
    ) -> Result<(LoopId, Vec<PendingPCurve>), ExactBRepSewingError> {
        let source_loop_item = source
            .loops
            .get(source_loop.0)
            .ok_or(ExactBRepSewingError::InvalidReference)?;
        let target_loop = self.topology.add_loop(source_loop_item.is_outer);
        let mut pcurves = Vec::with_capacity(source_loop_item.edges.len());
        for (edge_index, occurrence) in source_loop_item.edges.iter().enumerate() {
            let (edge, source_matches) = if let Some(value) = edges.get(&occurrence.edge_id.0) {
                *value
            } else {
                let value = self.copy_edge(source, occurrence.edge_id, vertices)?;
                edges.insert(occurrence.edge_id.0, value);
                value
            };
            let source_forward = occurrence.orientation == EdgeOrientation::Forward;
            self.topology.loops[target_loop.0].add_edge(OrientedEdge {
                edge_id: edge,
                orientation: if source_forward == source_matches {
                    EdgeOrientation::Forward
                } else {
                    EdgeOrientation::Reversed
                },
            });
            let pcurve = source
                .pcurve(source_face, source_loop, edge_index)
                .ok_or(ExactBRepSewingError::MissingPCurve)?;
            let target_range = self.topology.edges[edge.0].parameter_range;
            let curve = pcurve_migration::migrate_to_shared_edge_domain(
                &pcurve.curve,
                pcurve.parameter_range,
                target_range,
                source_matches,
                self.tolerance,
            )
            .map_err(|_| {
                trace_pcurve_migration_failure(
                    "certified-reparameterization",
                    source_face,
                    occurrence.edge_id,
                    edge,
                    pcurve.parameter_range,
                    target_range,
                    source_matches,
                );
                ExactBRepSewingError::InvalidPCurveParameterization
            })?;
            pcurves.push(PendingPCurve {
                loop_id: target_loop,
                edge_index,
                edge_id: edge,
                curve,
                parameter_range: target_range,
            });
        }
        Ok((target_loop, pcurves))
    }
}

struct PendingPCurve {
    loop_id: LoopId,
    edge_index: usize,
    edge_id: EdgeId,
    curve: rcmg_topo::ParametricCurve2D,
    parameter_range: (f32, f32),
}

fn trace_pcurve_migration_failure(
    stage: &str,
    source_face: FaceId,
    source_edge: EdgeId,
    target_edge: EdgeId,
    source_range: (f32, f32),
    target_range: (f32, f32),
    source_matches: bool,
) {
    if std::env::var_os("RCMG_TRACE_BOOLEAN_TIMING").is_some() {
        eprintln!(
            "RCMG sewing p-curve migration failure: stage={stage}, source_face={source_face:?}, source_edge={source_edge:?}, target_edge={target_edge:?}, source_range={source_range:?}, target_range={target_range:?}, source_matches={source_matches}"
        );
    }
}
