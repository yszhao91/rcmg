//! B-Rep 共享拓扑到 IGES 5.3 Type 502/504/508/510/514/186 的装配。

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::string::{String, ToString};
use alloc::vec;
use alloc::vec::Vec;

use rcmg_topo::{BRepTopology, EdgeOrientation, FaceId, FaceOrientation};

use super::geometry::{edge_curve, surface};
use super::pcurve::{isoparametric, pcurve};
use super::writer::{IgesWriter, boolean, integer, number};
use super::{IgesExportError, IgesExportOptions, validate};

/// 把当前精确 B-Rep 导出为 IGES 5.3 流形实体文本。
pub fn export_iges_brep(
    topology: &BRepTopology,
    options: &IgesExportOptions,
) -> Result<String, IgesExportError> {
    let mut topology = topology.clone();
    ensure_pcurves(&mut topology)?;
    validate(&topology, options)?;
    let maximum_coordinate = topology
        .vertices
        .iter()
        .flat_map(|vertex| {
            [
                vertex.point.x.abs(),
                vertex.point.y.abs(),
                vertex.point.z.abs(),
            ]
        })
        .fold(0.0_f32, f32::max);
    let mut writer = IgesWriter::new();
    TopologyExporter::new(&topology, &mut writer).export()?;
    writer.finish(options, maximum_coordinate)
}

struct TopologyExporter<'a, 'b> {
    topology: &'a BRepTopology,
    writer: &'b mut IgesWriter,
    vertex_list: i32,
    edge_list: i32,
    loops: BTreeMap<(usize, usize), i32>,
    faces: Vec<Option<i32>>,
    shells: BTreeMap<(usize, bool), i32>,
}

impl<'a, 'b> TopologyExporter<'a, 'b> {
    fn new(topology: &'a BRepTopology, writer: &'b mut IgesWriter) -> Self {
        Self {
            topology,
            writer,
            vertex_list: 0,
            edge_list: 0,
            loops: BTreeMap::new(),
            faces: alloc::vec![None; topology.faces.len()],
            shells: BTreeMap::new(),
        }
    }

    fn export(mut self) -> Result<(), IgesExportError> {
        let mut vertex_values = alloc::vec![integer(self.topology.vertices.len())];
        vertex_values.extend(self.topology.vertices.iter().flat_map(|vertex| {
            [
                number(vertex.point.x),
                number(vertex.point.y),
                number(vertex.point.z),
            ]
        }));
        self.vertex_list = self.writer.add(502, 1, None, "VERTICES", vertex_values);
        let mut curves = Vec::with_capacity(self.topology.edges.len());
        for edge in &self.topology.edges {
            let start = self.topology.vertices[edge.start_vertex.0].point;
            let end = self.topology.vertices[edge.end_vertex.0].point;
            curves.push(edge_curve(self.writer, edge, start, end)?);
        }
        let mut edge_values = alloc::vec![integer(self.topology.edges.len())];
        for (index, edge) in self.topology.edges.iter().enumerate() {
            edge_values.extend([
                curves[index].to_string(),
                self.vertex_list.to_string(),
                integer(edge.start_vertex.0 + 1),
                self.vertex_list.to_string(),
                integer(edge.end_vertex.0 + 1),
            ]);
        }
        self.edge_list = self.writer.add(504, 1, None, "EDGES", edge_values);
        for solid in &self.topology.solids {
            let outer = self.shell(solid.outer_shell.0, true)?;
            let mut values = vec![
                outer.to_string(),
                boolean(true),
                integer(solid.inner_shells.len()),
            ];
            for shell in &solid.inner_shells {
                values.extend([self.shell(shell.0, false)?.to_string(), boolean(false)]);
            }
            self.writer.add(186, 0, None, "SOLID", values);
        }
        Ok(())
    }

    fn shell(&mut self, index: usize, forward: bool) -> Result<i32, IgesExportError> {
        if let Some(value) = self.shells.get(&(index, forward)).copied() {
            return Ok(value);
        }
        let shell = self
            .topology
            .shells
            .get(index)
            .ok_or_else(|| IgesExportError::InvalidInput("实体引用无效壳".into()))?;
        if !shell.closed {
            return Err(IgesExportError::UnsupportedGeometry("开放壳".into()));
        }
        let mut values = vec![integer(shell.faces.len())];
        for face_id in &shell.faces {
            let face = self.face(face_id.0)?;
            let orientation =
                self.topology.faces[face_id.0].orientation == FaceOrientation::Forward;
            values.extend([face.to_string(), boolean(orientation == forward)]);
        }
        let value = self.writer.add(514, 1, None, "SHELL", values);
        self.shells.insert((index, forward), value);
        Ok(value)
    }

    fn face(&mut self, index: usize) -> Result<i32, IgesExportError> {
        if let Some(value) = self.faces.get(index).copied().flatten() {
            return Ok(value);
        }
        let face = self
            .topology
            .faces
            .get(index)
            .ok_or_else(|| IgesExportError::InvalidInput("壳引用无效面".into()))?;
        let mut loops = vec![self.loop_entity(index, face.outer_loop.0)?];
        for loop_id in &face.inner_loops {
            loops.push(self.loop_entity(index, loop_id.0)?);
        }
        let geometry = surface(self.writer, &face.surface)?;
        let mut values = vec![geometry.to_string(), integer(loops.len()), boolean(true)];
        values.extend(loops.into_iter().map(|value| value.to_string()));
        let value = self.writer.add(510, 1, None, "FACE", values);
        self.faces[index] = Some(value);
        Ok(value)
    }

    fn loop_entity(&mut self, face_index: usize, index: usize) -> Result<i32, IgesExportError> {
        if let Some(value) = self.loops.get(&(face_index, index)).copied() {
            return Ok(value);
        }
        let loop_item = self
            .topology
            .loops
            .get(index)
            .ok_or_else(|| IgesExportError::InvalidInput("面引用无效环".into()))?;
        let mut values = vec![integer(loop_item.edges.len())];
        for (edge_index, occurrence) in loop_item.edges.iter().enumerate() {
            let association = self
                .topology
                .pcurve(FaceId(face_index), loop_item.id, edge_index)
                .ok_or_else(|| IgesExportError::InvalidInput("面边缺少权威 pcurve".into()))?;
            if association.edge_id != occurrence.edge_id {
                return Err(IgesExportError::InvalidInput(
                    "pcurve 与环边引用不一致".into(),
                ));
            }
            let curve = pcurve(self.writer, association)?;
            values.extend([
                "0".into(),
                self.edge_list.to_string(),
                integer(occurrence.edge_id.0 + 1),
                boolean(occurrence.orientation == EdgeOrientation::Forward),
                "1".into(),
                boolean(isoparametric(association)),
                curve.to_string(),
            ]);
        }
        let value = self.writer.add(508, 1, None, "LOOP", values);
        self.loops.insert((face_index, index), value);
        Ok(value)
    }
}

fn ensure_pcurves(topology: &mut BRepTopology) -> Result<(), IgesExportError> {
    for face_index in 0..topology.faces.len() {
        let face_id = FaceId(face_index);
        let face = topology.faces[face_index].clone();
        let loops = core::iter::once(face.outer_loop)
            .chain(face.inner_loops)
            .collect::<Vec<_>>();
        let complete = loops.iter().all(|loop_id| {
            topology.loops[loop_id.0]
                .edges
                .iter()
                .enumerate()
                .all(|(edge_index, _)| topology.pcurve(face_id, *loop_id, edge_index).is_some())
        });
        if complete {
            continue;
        }
        topology.pcurves.retain(|item| item.face_id != face_id);
        crate::exact_import_pcurve::populate_imported_face_pcurves(topology, face_id, 1.0e-6)
            .map_err(|error| {
                IgesExportError::UnsupportedGeometry(format!(
                    "面 {face_index} 无法生成 pcurve: {error}"
                ))
            })?;
    }
    Ok(())
}
