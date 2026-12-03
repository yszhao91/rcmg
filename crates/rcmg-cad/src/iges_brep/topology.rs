//! IGES Loop/Face/Shell/Manifold Solid 的拓扑装配和方向组合。

use alloc::format;
use alloc::vec::Vec;

use rcmg_core::Result;
use rcmg_topo::{EdgeOrientation, FaceId, FaceOrientation, LoopId, OrientedEdge, ShellId};

use crate::exact_import_pcurve::populate_imported_face_pcurves;
use crate::iges::{IgesEntity, IgesTransformation};

use super::{IgesBrepBuilder, IgesSubentityRef, parse_error, record_context};

impl IgesBrepBuilder<'_> {
    pub(super) fn solid(
        &mut self,
        reference: i32,
        inherited: IgesTransformation,
    ) -> Result<usize> {
        let transform = inherited.compose(self.file.entity_transformation(reference)?);
        record_context(&mut self.solid_contexts, reference, transform, "实体")?;
        if let Some(index) = self.solid_sources.get(&reference) { return Ok(*index) }
        let Some(IgesEntity::ManifoldSolidBrep { outer_shell, void_shells, .. }) = self.file.get_entity(reference) else {
            return Err(parse_error(format!("IGES D{reference} 不是 Type 186 实体")));
        };
        let outer = outer_shell.clone();
        let voids = void_shells.clone();
        let outer_id = self.shell(outer.shell, outer.forward, transform)?;
        let index = self.topology.add_solid(outer_id);
        for item in voids {
            let shell_id = self.shell(item.shell, item.forward, transform)?;
            self.topology.solids[index].add_inner_shell(shell_id);
        }
        self.solid_sources.insert(reference, index);
        Ok(index)
    }

    fn shell(
        &mut self,
        reference: i32,
        forward: bool,
        inherited: IgesTransformation,
    ) -> Result<ShellId> {
        let transform = inherited.compose(self.file.entity_transformation(reference)?);
        record_context(&mut self.shell_contexts, (reference, forward), transform, "壳")?;
        if let Some(id) = self.shells.get(&(reference, forward)) { return Ok(*id) }
        let Some(IgesEntity::Shell { closed, faces, .. }) = self.file.get_entity(reference) else {
            return Err(parse_error(format!("IGES D{reference} 不是 Type 514 壳")));
        };
        if !closed { return Err(parse_error(format!("IGES 实体不能使用开放壳 D{reference}"))); }
        let uses = faces.clone();
        let shell_id = self.topology.add_shell(true);
        self.shells.insert((reference, forward), shell_id);
        for item in uses {
            let face_id = self.face(item.face, item.forward == forward, transform)?;
            self.topology.shells[shell_id.0].add_face(face_id);
        }
        Ok(shell_id)
    }

    fn face(
        &mut self,
        reference: i32,
        forward: bool,
        inherited: IgesTransformation,
    ) -> Result<FaceId> {
        let transform = inherited.compose(self.file.entity_transformation(reference)?);
        record_context(&mut self.face_contexts, reference, transform, "面")?;
        if let Some(id) = self.faces.get(&reference) {
            if self.face_directions.get(&reference).copied() != Some(forward) {
                return Err(parse_error(format!("IGES 面 D{reference} 被壳以冲突方向重复使用")));
            }
            return Ok(*id);
        }
        let Some(IgesEntity::Face { surface, outer_loop_first, loops, .. }) = self.file.get_entity(reference) else {
            return Err(parse_error(format!("IGES D{reference} 不是 Type 510 面")));
        };
        if !outer_loop_first || loops.is_empty() {
            return Err(parse_error(format!("IGES 面 D{reference} 缺少显式外环")));
        }
        let surface_reference = *surface;
        let loop_references = loops.clone();
        let outer_reference = loop_references[0];
        let outer = self.loop_entity(outer_reference, true, transform)?;
        let mut inner = Vec::new();
        let mut loop_pairs = alloc::vec![(outer_reference, outer)];
        for loop_reference in loop_references.into_iter().skip(1) {
            let loop_id = self.loop_entity(loop_reference, false, transform)?;
            inner.push(loop_id); loop_pairs.push((loop_reference, loop_id));
        }
        let surface = self.surface_with_context(surface_reference, transform)?;
        let face_id = self.topology.add_face(surface, outer);
        self.topology.faces[face_id.0].inner_loops = inner;
        self.topology.faces[face_id.0].orientation = if forward {
            FaceOrientation::Forward
        } else {
            FaceOrientation::Reversed
        };
        if !self.attach_face_pcurves(face_id, &loop_pairs)? {
            populate_imported_face_pcurves(&mut self.topology, face_id, 1.0e-6)
                .map_err(|error| parse_error(format!("IGES 面 D{reference} pcurve 失败: {error}")))?;
        }
        self.faces.insert(reference, face_id);
        self.face_directions.insert(reference, forward);
        Ok(face_id)
    }

    fn loop_entity(
        &mut self,
        reference: i32,
        is_outer: bool,
        inherited: IgesTransformation,
    ) -> Result<LoopId> {
        let transform = inherited.compose(self.file.entity_transformation(reference)?);
        record_context(&mut self.loop_contexts, (reference, is_outer), transform, "环")?;
        if let Some(id) = self.loops.get(&(reference, is_outer)) { return Ok(*id) }
        let Some(IgesEntity::Loop { uses, .. }) = self.file.get_entity(reference) else {
            return Err(parse_error(format!("IGES D{reference} 不是 Type 508 环")));
        };
        let uses = uses.clone();
        let mut edges = Vec::with_capacity(uses.len());
        for item in uses {
            if item.is_vertex {
                return Err(parse_error(format!("IGES 环 D{reference} 包含孤立顶点使用")));
            }
            let edge_id = self.edge(
                IgesSubentityRef { entity: item.list, index: item.index }, transform,
            )?;
            edges.push(OrientedEdge {
                edge_id,
                orientation: if item.forward { EdgeOrientation::Forward } else { EdgeOrientation::Reversed },
            });
        }
        let loop_id = self.topology.add_loop(is_outer);
        self.topology.loops[loop_id.0].edges = edges;
        self.loops.insert((reference, is_outer), loop_id);
        Ok(loop_id)
    }
}
