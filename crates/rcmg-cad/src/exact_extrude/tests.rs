//! 原永久来源完整性回归；机械移叶，不改fixture/断言。
use super::*;
use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_topo::CurveGeometry;

fn edge(name: &str, start: [f32; 3], end: [f32; 3]) -> ExactProfileEdge {
    let start = XYZ::new(start[0], start[1], start[2]);
    let end = XYZ::new(end[0], end[1], end[2]);
    ExactProfileEdge {
        source_name: name.into(),
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0.0, 1.0),
    }
}

#[test]
fn exact_extrude_reports_provenance_for_every_created_subshape() {
    let outer = ExactProfileLoop {
        source_name: "outer".into(),
        edges: vec![
            edge("bottom", [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
            edge("right", [2.0, 0.0, 0.0], [2.0, 1.0, 0.0]),
            edge("top", [2.0, 1.0, 0.0], [0.0, 1.0, 0.0]),
            edge("left", [0.0, 1.0, 0.0], [0.0, 0.0, 0.0]),
        ],
    };
    let result = extrude_exact_regions(
        &[ExactProfileRegion {
            source_name: "plate".into(),
            outer,
            holes: Vec::new(),
        }],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 3.0),
        1.0e-6,
    )
    .expect("矩形精确拉伸应成功");

    let topology_count = result.topology.vertices.len()
        + result.topology.edges.len()
        + result.topology.loops.len()
        + result.topology.faces.len()
        + result.topology.shells.len()
        + result.topology.solids.len();
    let mapped_count = result.edges.len() * 7 + result.loops.len() * 2 + result.regions.len() * 4;
    assert_eq!(mapped_count, topology_count);
    assert_eq!(result.edges.len(), 4);
    assert_eq!(result.loops.len(), 1);
    assert_eq!(result.regions.len(), 1);
}
