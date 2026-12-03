//! 选择性反裁剪的拓扑复制器。

use alloc::collections::{BTreeMap, BTreeSet};
use alloc::format;
use alloc::string::ToString;
use alloc::vec::Vec;

use rcmg_topo::{
    BRepPCurve, BRepTopology, EdgeId, EdgeOrientation, FaceId, LoopId, OrientedEdge, VertexId,
};

use crate::exact_surface_untrim::{
    ExactSurfaceUntrimElement, ExactSurfaceUntrimProvenance, ExactSurfaceUntrimResult,
};

use super::model::{ExactSelectiveUntrimError, ExactSurfaceInnerTrimSelection};

pub(super) fn copy_selected_faces(
    source_name: &str,
    source: &BRepTopology,
    selections: &[ExactSurfaceInnerTrimSelection],
) -> Result<ExactSurfaceUntrimResult, ExactSelectiveUntrimError> {
    let mut state = CopyState {
        source_name,
        source,
        topology: BRepTopology::new(),
        provenance: Vec::new(),
    };
    for selection in selections {
        state.copy_face(selection)?;
    }
    state
        .topology
        .validate()
        .map_err(|_| ExactSelectiveUntrimError::InvalidResult)?;
    Ok(ExactSurfaceUntrimResult {
        topology: state.topology,
        provenance: state.provenance,
    })
}

struct CopyState<'a> {
    source_name: &'a str,
    source: &'a BRepTopology,
    topology: BRepTopology,
    provenance: Vec<ExactSurfaceUntrimProvenance>,
}

impl CopyState<'_> {
    fn copy_face(
        &mut self,
        selection: &ExactSurfaceInnerTrimSelection,
    ) -> Result<(), ExactSelectiveUntrimError> {
        let source_face = self
            .source
            .faces
            .get(selection.face.0)
            .cloned()
            .ok_or(ExactSelectiveUntrimError::MissingFace(selection.face))?;
        let removed = selection
            .removed_inner_loops
            .iter()
            .copied()
            .collect::<BTreeSet<_>>();
        let result_face_id = FaceId(self.topology.faces.len());
        let mut vertices = BTreeMap::new();
        let mut edges = BTreeMap::new();
        let outer = self.copy_loop(
            selection.face,
            source_face.outer_loop,
            result_face_id,
            true,
            &mut vertices,
            &mut edges,
        )?;
        let face = self.topology.add_face(source_face.surface, outer);
        self.topology.faces[face.0].orientation = source_face.orientation;
        for loop_id in source_face
            .inner_loops
            .iter()
            .filter(|id| !removed.contains(id))
        {
            let copied = self.copy_loop(
                selection.face,
                *loop_id,
                result_face_id,
                false,
                &mut vertices,
                &mut edges,
            )?;
            self.topology.faces[face.0].add_inner_loop(copied);
        }
        let shell = self.topology.add_shell(false);
        self.topology.shells[shell.0].add_face(face);
        let source = format!("{}/face/{}", self.source_name, selection.face.0);
        self.provenance.push(ExactSurfaceUntrimProvenance {
            source_name: source.clone(),
            role: "selectively_untrimmed_face".to_string(),
            element: ExactSurfaceUntrimElement::Face(face),
        });
        self.provenance.push(ExactSurfaceUntrimProvenance {
            source_name: source,
            role: "selectively_untrimmed_shell".to_string(),
            element: ExactSurfaceUntrimElement::Shell(shell),
        });
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    fn copy_loop(
        &mut self,
        source_face: FaceId,
        source_loop: LoopId,
        result_face: FaceId,
        is_outer: bool,
        vertices: &mut BTreeMap<VertexId, VertexId>,
        edges: &mut BTreeMap<EdgeId, EdgeId>,
    ) -> Result<LoopId, ExactSelectiveUntrimError> {
        let source_boundary = self
            .source
            .loops
            .get(source_loop.0)
            .cloned()
            .ok_or(ExactSelectiveUntrimError::MissingLoop(source_loop))?;
        let result_loop = self.topology.add_loop(is_outer);
        for (edge_index, oriented) in source_boundary.edges.iter().enumerate() {
            let source_edge = self
                .source
                .edges
                .get(oriented.edge_id.0)
                .ok_or(ExactSelectiveUntrimError::MissingEdge(oriented.edge_id))?;
            let edge = if let Some(edge) = edges.get(&oriented.edge_id) {
                *edge
            } else {
                let start = copy_vertex(
                    self.source,
                    &mut self.topology,
                    vertices,
                    source_edge.start_vertex,
                )?;
                let end = copy_vertex(
                    self.source,
                    &mut self.topology,
                    vertices,
                    source_edge.end_vertex,
                )?;
                let edge = self.topology.add_edge(
                    start,
                    end,
                    source_edge.curve.clone(),
                    source_edge.parameter_range,
                );
                self.topology.edges[edge.0].degenerate = source_edge.degenerate;
                edges.insert(oriented.edge_id, edge);
                self.provenance.push(ExactSurfaceUntrimProvenance {
                    source_name: format!(
                        "{}/face/{}/edge/{}",
                        self.source_name, source_face.0, oriented.edge_id.0,
                    ),
                    role: "retained_boundary".to_string(),
                    element: ExactSurfaceUntrimElement::Edge(edge),
                });
                edge
            };
            self.topology.loops[result_loop.0].add_edge(match oriented.orientation {
                EdgeOrientation::Forward => OrientedEdge::forward(edge),
                EdgeOrientation::Reversed => OrientedEdge::reversed(edge),
            });
            let pcurve = self
                .source
                .pcurve(source_face, source_loop, edge_index)
                .cloned()
                .ok_or(ExactSelectiveUntrimError::MissingPCurve {
                    face: source_face,
                    loop_id: source_loop,
                })?;
            self.topology.add_pcurve(BRepPCurve {
                face_id: result_face,
                loop_id: result_loop,
                edge_index,
                edge_id: edge,
                curve: pcurve.curve,
                parameter_range: pcurve.parameter_range,
            });
        }
        Ok(result_loop)
    }
}

fn copy_vertex(
    source: &BRepTopology,
    target: &mut BRepTopology,
    vertices: &mut BTreeMap<VertexId, VertexId>,
    source_id: VertexId,
) -> Result<VertexId, ExactSelectiveUntrimError> {
    if let Some(vertex) = vertices.get(&source_id) {
        return Ok(*vertex);
    }
    let source_vertex = source
        .vertices
        .get(source_id.0)
        .ok_or(ExactSelectiveUntrimError::MissingVertex(source_id))?;
    let vertex = target.add_vertex(source_vertex.point);
    target.vertices[vertex.0].tolerance = source_vertex.tolerance;
    vertices.insert(source_id, vertex);
    Ok(vertex)
}
