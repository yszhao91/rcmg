//! 贯穿圆柱参与布尔运算时的周期缝与局部公差证书回归。

use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, execute_brep_boolean,
};
use rcmg_cad::exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveOptions};
use rcmg_cad::{ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, extrude_exact_regions};
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, EdgeOrientation, FaceOrientation};

const TOLERANCE: f32 = 1.0e-6;

#[test]
fn through_cylinder_welds_its_periodic_rings_with_local_tolerance_certificates() {
    let target = extrude_exact_regions(
        &[rectangle_region()],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 8.0),
        TOLERANCE,
    )
    .expect("矩形宿主必须可精确拉伸");
    let cutter = ExactPrimitiveFactory::cylinder(
        XYZ::new(0.0, 0.0, -17.3),
        XYZ::new(0.0, 0.0, 1.0),
        7.0,
        52.7,
        ExactPrimitiveOptions {
            tolerance: TOLERANCE,
        },
    )
    .expect("贯穿圆柱刀具必须可构造");

    let options = ExactAnalyticBooleanPipelineOptions {
        geometric_tolerance: TOLERANCE,
        ..ExactAnalyticBooleanPipelineOptions::default()
    };
    let result = execute_brep_boolean(
        &target.topology,
        &cutter,
        ExactBooleanOperation::Difference,
        options,
    )
    .expect("贯穿圆柱必须完成周期交线物化与双侧焊接");

    result.topology.validate().expect("差集结果拓扑必须有效");
    assert_eq!(
        result
            .topology
            .periodic_seam_edges()
            .iter()
            .filter(|&&v| v)
            .count(),
        1,
        "非零相位的贯穿圆孔保留一张周期内壁，不能漏判参数接缝"
    );
    assert_eq!(result.topology.solids.len(), 1);
    let shell = &result.topology.shells[result.topology.solids[0].outer_shell.0];
    assert!(shell.closed);
    let mut uses = vec![Vec::new(); result.topology.edges.len()];
    for face_id in &shell.faces {
        let face = &result.topology.faces[face_id.0];
        for loop_id in core::iter::once(&face.outer_loop).chain(&face.inner_loops) {
            for occurrence in &result.topology.loops[loop_id.0].edges {
                let orientation = if face.orientation == FaceOrientation::Reversed {
                    reverse_orientation(occurrence.orientation)
                } else {
                    occurrence.orientation
                };
                uses[occurrence.edge_id.0].push(orientation);
            }
        }
    }
    let invalid_uses = uses
        .iter()
        .enumerate()
        .filter(|(index, items)| {
            !result.topology.edges[*index].degenerate
                && !items.is_empty()
                && (items.len() != 2
                    || !items.contains(&EdgeOrientation::Forward)
                    || !items.contains(&EdgeOrientation::Reversed))
        })
        .collect::<Vec<_>>();
    assert!(
        invalid_uses.is_empty(),
        "闭壳边必须恰好被正反向各使用一次: {invalid_uses:?}"
    );
}

const fn reverse_orientation(orientation: EdgeOrientation) -> EdgeOrientation {
    match orientation {
        EdgeOrientation::Forward => EdgeOrientation::Reversed,
        EdgeOrientation::Reversed => EdgeOrientation::Forward,
    }
}

fn rectangle_region() -> ExactProfileRegion {
    let points = [[-20.0, -15.0], [20.0, -15.0], [20.0, 15.0], [-20.0, 15.0]];
    let edges = (0..points.len())
        .map(|index| {
            let start = point(points[index]);
            let end = point(points[(index + 1) % points.len()]);
            ExactProfileEdge {
                source_name: format!("rectangle/{index}"),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0.0, 1.0),
            }
        })
        .collect();
    ExactProfileRegion {
        source_name: "rectangle".into(),
        outer: ExactProfileLoop {
            source_name: "rectangle/outer".into(),
            edges,
        },
        holes: Vec::new(),
    }
}

fn point(value: [f32; 2]) -> XYZ<f32> {
    XYZ::new(value[0], value[1], 0.0)
}
