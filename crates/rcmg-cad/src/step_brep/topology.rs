//! STEP 面、环、壳和方向语义的拓扑装配。

use alloc::format;
use alloc::vec::Vec;

use rcmg_core::Result;
use rcmg_topo::{EdgeOrientation, FaceId, FaceOrientation, LoopId, OrientedEdge, ShellId};

use crate::step::StepEntity;

use super::{StepBrepBuilder, parse_error};
use crate::exact_import_pcurve::populate_imported_face_pcurves;

impl StepBrepBuilder<'_> {
    pub(super) fn shell(&mut self, reference: i32) -> Result<ShellId> {
        if let Some(id) = self.shells.get(&reference) { return Ok(*id) }
        let Some(StepEntity::ClosedShell { faces, .. }) = self.file.get_entity(reference) else {
            return Err(parse_error(format!("实体 #{reference} 不是 CLOSED_SHELL")));
        };
        let face_references = faces.clone();
        let shell_id = self.topology.add_shell(true);
        self.shells.insert(reference, shell_id);
        for face_reference in face_references {
            let face_id = self.face(face_reference)?;
            self.topology.shells[shell_id.0].add_face(face_id);
        }
        Ok(shell_id)
    }

    fn face(&mut self, reference: i32) -> Result<FaceId> {
        if let Some(id) = self.faces.get(&reference) { return Ok(*id) }
        let Some(StepEntity::AdvancedFace {
            bounds, surface, same_sense, ..
        }) = self.file.get_entity(reference) else {
            return Err(parse_error(format!("实体 #{reference} 不是 ADVANCED_FACE")));
        };
        let bound_references = bounds.clone();
        let surface_reference = *surface;
        let same_sense = *same_sense;
        let mut outer = None;
        let mut inner = Vec::new();
        for bound in bound_references {
            let (edges, is_outer, orientation) = self.file.parse_face_bound_entity(bound)?;
            let loop_id = self.loop_from_edges(&edges, is_outer, orientation)?;
            if is_outer {
                if outer.replace(loop_id).is_some() {
                    return Err(parse_error(format!("面 #{reference} 包含多个外环")));
                }
            } else {
                inner.push(loop_id);
            }
        }
        let outer = outer.ok_or_else(|| parse_error(format!("面 #{reference} 缺少外环")))?;
        let surface = self.file.parse_surface_geometry(surface_reference)?;
        let face_id = self.topology.add_face(surface, outer);
        self.topology.faces[face_id.0].inner_loops = inner;
        self.topology.faces[face_id.0].orientation = if same_sense {
            FaceOrientation::Forward
        } else {
            FaceOrientation::Reversed
        };
        populate_imported_face_pcurves(&mut self.topology, face_id, 1.0e-6)
            .map_err(|error| parse_error(format!("面 #{reference} 参数曲线失败: {error}")))?;
        self.faces.insert(reference, face_id);
        Ok(face_id)
    }

    fn loop_from_edges(
        &mut self,
        references: &[i32],
        is_outer: bool,
        bound_orientation: bool,
    ) -> Result<LoopId> {
        let mut oriented = Vec::with_capacity(references.len());
        for reference in references {
            let Some(StepEntity::OrientedEdge { edge, orientation, .. }) = self.file.get_entity(*reference) else {
                return Err(parse_error(format!("实体 #{reference} 不是 ORIENTED_EDGE")));
            };
            let edge_id = self.edge(*edge)?;
            oriented.push(if *orientation {
                OrientedEdge::forward(edge_id)
            } else {
                OrientedEdge::reversed(edge_id)
            });
        }
        if !bound_orientation {
            oriented.reverse();
            for edge in &mut oriented {
                edge.orientation = match edge.orientation {
                    EdgeOrientation::Forward => EdgeOrientation::Reversed,
                    EdgeOrientation::Reversed => EdgeOrientation::Forward,
                };
            }
        }
        let loop_id = self.topology.add_loop(is_outer);
        self.topology.loops[loop_id.0].edges = oriented;
        Ok(loop_id)
    }
}
