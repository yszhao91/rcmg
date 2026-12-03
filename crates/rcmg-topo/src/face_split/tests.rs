//! 闭环面分割的参数域方向回归。

use super::*;
use crate::{CurveGeometry, SurfaceGeometry};
use alloc::vec;
use rcmg_core::XYZ;

#[test]
fn closed_separator_inherits_clockwise_source_winding() {
    let mut topology = BRepTopology::new();
    let points = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
    ];
    let vertices = points.map(|point| topology.add_vertex(point));
    let boundary = topology.add_loop(true);
    for index in 0..4 {
        let next = (index + 1) % 4;
        let edge = topology.add_edge(
            vertices[index],
            vertices[next],
            CurveGeometry::Line {
                start: points[index],
                end: points[next],
            },
            (0.0, 1.0),
        );
        topology.loops[boundary.0].add_edge(OrientedEdge::forward(edge));
    }
    let face = topology.add_face(
        SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::Line {
                start: points[0],
                end: points[1],
            },
            direction: XYZ::new(0.0, 0.0, 1.0),
        },
        boundary,
    );
    for (edge_index, &(start, end)) in [
        ([0.0, 0.0], [0.0, 1.0]),
        ([0.0, 1.0], [1.0, 1.0]),
        ([1.0, 1.0], [1.0, 0.0]),
        ([1.0, 0.0], [0.0, 0.0]),
    ]
    .iter()
    .enumerate()
    {
        topology.add_pcurve(BRepPCurve {
            face_id: face,
            loop_id: boundary,
            edge_index,
            edge_id: topology.loops[boundary.0].edges[edge_index].edge_id,
            curve: ParametricCurve2D::Line {
                origin: start,
                direction: [end[0] - start[0], end[1] - start[1]],
            },
            parameter_range: (0.0, 1.0),
        });
    }

    let first_start = topology.add_vertex(XYZ::new(0.25, 0.25, 0.0));
    let first_end = topology.add_vertex(XYZ::new(0.75, 0.25, 0.0));
    let first = topology.add_edge(
        first_start,
        first_end,
        CurveGeometry::Line {
            start: topology.vertices[first_start.0].point,
            end: topology.vertices[first_end.0].point,
        },
        (0.0, 1.0),
    );
    let second = topology.add_edge(
        first_end,
        first_start,
        CurveGeometry::Line {
            start: topology.vertices[first_end.0].point,
            end: topology.vertices[first_start.0].point,
        },
        (0.0, 1.0),
    );
    let separator = vec![occurrence(first), occurrence(second)];

    let inherited = inherit_source_outer_winding(&topology, face, &separator);

    assert_eq!(inherited[0].edge, OrientedEdge::reversed(second));
    assert_eq!(inherited[1].edge, OrientedEdge::reversed(first));
    assert_eq!(inherited[0].pcurve, separator[1].pcurve);
}

fn occurrence(edge: EdgeId) -> FaceSplitOccurrence {
    FaceSplitOccurrence {
        edge: OrientedEdge::forward(edge),
        pcurve: ParametricCurve2D::Line {
            origin: [0.0, 0.0],
            direction: [1.0, 0.0],
        },
        parameter_range: (0.0, 1.0),
    }
}
