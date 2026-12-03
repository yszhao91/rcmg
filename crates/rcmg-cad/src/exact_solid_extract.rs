//! 从复合 B-Rep 中提取单个实体及其原始面映射。

extern crate alloc;

use alloc::{collections::BTreeSet, vec, vec::Vec};
use rcmg_topo::{BRepPCurve, BRepTopology, FaceId, OrientedEdge};

/// 一个无孤儿拓扑的单实体副本。
pub(crate) struct ExtractedBrepSolid {
    pub(crate) topology: BRepTopology,
    /// 新拓扑面 ID 到来源拓扑面 ID 的映射。
    pub(crate) source_faces: Vec<FaceId>,
}

/// 复制指定实体可达的顶点、边、环、面、壳和 p-curve，并压紧全部 ID。
pub(crate) fn extract_brep_solid(
    source: &BRepTopology,
    solid_index: usize,
) -> Option<ExtractedBrepSolid> {
    let solid = source.solids.get(solid_index)?;
    let shell_ids = core::iter::once(solid.outer_shell)
        .chain(solid.inner_shells.iter().copied())
        .collect::<BTreeSet<_>>();
    let mut face_ids = BTreeSet::new();
    for shell_id in &shell_ids {
        face_ids.extend(source.shells.get(shell_id.0)?.faces.iter().copied());
    }
    let mut loop_ids = BTreeSet::new();
    for face_id in &face_ids {
        let face = source.faces.get(face_id.0)?;
        loop_ids.insert(face.outer_loop);
        loop_ids.extend(face.inner_loops.iter().copied());
    }
    let mut edge_ids = BTreeSet::new();
    for loop_id in &loop_ids {
        edge_ids.extend(
            source
                .loops
                .get(loop_id.0)?
                .edges
                .iter()
                .map(|edge| edge.edge_id),
        );
    }
    let mut vertex_ids = BTreeSet::new();
    for edge_id in &edge_ids {
        let edge = source.edges.get(edge_id.0)?;
        vertex_ids.extend([edge.start_vertex, edge.end_vertex]);
    }

    let mut topology = BRepTopology::new();
    let mut vertex_map = vec![None; source.vertices.len()];
    for old in vertex_ids {
        let vertex = source.vertices.get(old.0)?;
        let new = topology.add_vertex(vertex.point);
        topology.vertices[new.0].tolerance = vertex.tolerance;
        vertex_map[old.0] = Some(new);
    }
    let mut edge_map = vec![None; source.edges.len()];
    for old in edge_ids {
        let edge = source.edges.get(old.0)?;
        let new = topology.add_edge(
            vertex_map[edge.start_vertex.0]?,
            vertex_map[edge.end_vertex.0]?,
            edge.curve.clone(),
            edge.parameter_range,
        );
        topology.edges[new.0].degenerate = edge.degenerate;
        edge_map[old.0] = Some(new);
    }
    let mut loop_map = vec![None; source.loops.len()];
    for old in loop_ids {
        let source_loop = source.loops.get(old.0)?;
        let new = topology.add_loop(source_loop.is_outer);
        topology.loops[new.0].edges = source_loop
            .edges
            .iter()
            .map(|edge| {
                Some(OrientedEdge {
                    edge_id: edge_map[edge.edge_id.0]?,
                    orientation: edge.orientation,
                })
            })
            .collect::<Option<Vec<_>>>()?;
        loop_map[old.0] = Some(new);
    }
    let mut face_map = vec![None; source.faces.len()];
    let mut source_faces = Vec::with_capacity(face_ids.len());
    for old in face_ids {
        let face = source.faces.get(old.0)?;
        let new = topology.add_face(face.surface.clone(), loop_map[face.outer_loop.0]?);
        topology.faces[new.0].inner_loops = face
            .inner_loops
            .iter()
            .map(|loop_id| loop_map[loop_id.0])
            .collect::<Option<Vec<_>>>()?;
        topology.faces[new.0].orientation = face.orientation;
        face_map[old.0] = Some(new);
        source_faces.push(old);
    }
    let mut shell_map = vec![None; source.shells.len()];
    for old in &shell_ids {
        let shell = source.shells.get(old.0)?;
        let new = topology.add_shell(shell.closed);
        topology.shells[new.0].faces = shell
            .faces
            .iter()
            .map(|face_id| face_map[face_id.0])
            .collect::<Option<Vec<_>>>()?;
        shell_map[old.0] = Some(new);
    }
    let new_solid = topology.add_solid(shell_map[solid.outer_shell.0]?);
    topology.solids[new_solid].inner_shells = solid
        .inner_shells
        .iter()
        .map(|shell_id| shell_map[shell_id.0])
        .collect::<Option<Vec<_>>>()?;
    for pcurve in &source.pcurves {
        let (Some(face_id), Some(loop_id), Some(edge_id)) = (
            face_map.get(pcurve.face_id.0).copied().flatten(),
            loop_map.get(pcurve.loop_id.0).copied().flatten(),
            edge_map.get(pcurve.edge_id.0).copied().flatten(),
        ) else {
            continue;
        };
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index: pcurve.edge_index,
            edge_id,
            curve: pcurve.curve.clone(),
            parameter_range: pcurve.parameter_range,
        });
    }
    topology.validate().ok()?;
    Some(ExtractedBrepSolid {
        topology,
        source_faces,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, extrude_exact_regions,
    };
    use alloc::string::ToString;
    use rcmg_core::XYZ;
    use rcmg_curve::NurbsCurve;
    use rcmg_topo::{
        CurveGeometry, ExactParameterFaceDomain, PCurveDomainOptions,
    };

    #[test]
    fn extracted_solids_preserve_closed_parameter_domains_after_endpoint_anchoring() {
        let regions = [curved_region(0.0), curved_region(4.0)];
        let source = extrude_exact_regions(
            &regions,
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 2.0),
            1.0e-5,
        )
        .expect("容差内端点误差应在生成拓扑前完成锚定")
        .topology;

        assert_eq!(source.solids.len(), 2);
        assert_domains_closed(&source);
        for solid_index in 0..source.solids.len() {
            let extracted = extract_brep_solid(&source, solid_index)
                .expect("有效复合实体应可提取为压紧的单实体拓扑");
            assert_eq!(extracted.topology.solids.len(), 1);
            assert_eq!(extracted.source_faces.len(), extracted.topology.faces.len());
            assert_domains_closed(&extracted.topology);
        }
    }

    fn curved_region(offset: f32) -> ExactProfileRegion {
        let point = |x, y| XYZ::new(x + offset, y, 0.0);
        let control_points = vec![
            point(0.0, 0.0),
            point(0.6, 0.25),
            point(1.4, -0.25),
            point(2.0, 0.0),
        ];
        let support = NurbsCurve::new(
            control_points,
            vec![1.0; 4],
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            3,
        );
        let start = support.evaluate(0.1);
        let mut end = support.evaluate(0.9);
        end.x -= 4.0e-6;
        ExactProfileRegion {
            source_name: format!("region-{offset}"),
            outer: ExactProfileLoop {
                source_name: format!("loop-{offset}"),
                edges: vec![
                    ExactProfileEdge {
                        source_name: "curved-bottom".to_string(),
                        start,
                        end,
                        curve: CurveGeometry::Nurbs(support),
                        parameter_range: (0.1, 0.9),
                    },
                    line("right", end, point(2.0, 1.0)),
                    line("top", point(2.0, 1.0), point(0.0, 1.0)),
                    line("left", point(0.0, 1.0), start),
                ],
            },
            holes: Vec::new(),
        }
    }

    fn line(name: &str, start: XYZ<f32>, end: XYZ<f32>) -> ExactProfileEdge {
        ExactProfileEdge {
            source_name: name.to_string(),
            start,
            end,
            curve: CurveGeometry::Line { start, end },
            parameter_range: (0.0, 1.0),
        }
    }

    fn assert_domains_closed(topology: &BRepTopology) {
        for face in &topology.faces {
            ExactParameterFaceDomain::from_topology(topology, face.id)
                .and_then(|domain| domain.tessellate(PCurveDomainOptions::default()))
                .unwrap_or_else(|error| panic!("面 {:?} 参数域应闭合: {error}", face.id));
        }
    }
}
