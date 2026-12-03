//! 原公共离散入口的精度耗尽合同与小型总量观察。

use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

use crate::tessellation::{
    TessellationOptions, evaluate_curve, tessellate_brep, tessellate_curve, tessellate_face,
};
use crate::{BRepTopology, CurveGeometry, OrientedEdge, SurfaceGeometry};

const QUARTER_TURN: f32 = f32::from_bits(0x3fc9_0fdb);

fn arc() -> CurveGeometry {
    CurveGeometry::Arc {
        center: XYZ::new(0.0, 0.0, 0.0),
        radius: 1.0,
        start_angle: 0.0,
        end_angle: QUARTER_TURN,
    }
}

#[test]
fn public_curve_rejects_unmet_tolerance_at_depth_limit() {
    let curve = arc();
    let result = tessellate_curve(
        &curve,
        (0.0, QUARTER_TURN),
        TessellationOptions {
            chord_tolerance: 1.0e-4,
            max_curve_depth: 1,
        },
    );
    assert!(
        result.is_err(),
        "单位圆弧两段的几何弦高下界>0.076，远超1e-4；深度用尽不能报成功: {result:?}"
    );
}

#[test]
fn public_curve_accepts_tolerance_satisfied_at_depth_limit() {
    let curve = arc();
    let points = tessellate_curve(
        &curve,
        (0.0, QUARTER_TURN),
        TessellationOptions {
            chord_tolerance: 0.1,
            max_curve_depth: 1,
        },
    )
    .expect("同深度下已满足几何误差的圆弧必须成功");
    assert_eq!(points.len(), 3);
    assert_eq!(points[0], evaluate_curve(&curve, 0.0));
    assert_eq!(points[2], evaluate_curve(&curve, QUARTER_TURN));
}

#[test]
fn two_small_plane_faces_observe_total_output_without_limit_api() {
    let mut topology = BRepTopology::new();
    let faces = [0.0, 2.0].map(|left| {
        let points = [
            XYZ::new(left, 0.0, 0.0),
            XYZ::new(left + 1.0, 0.0, 0.0),
            XYZ::new(left + 1.0, 1.0, 0.0),
            XYZ::new(left, 1.0, 0.0),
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
        topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(
                points[0],
                XYZ::new(1.0, 0.0, 0.0),
                XYZ::new(0.0, 1.0, 0.0),
            )),
            boundary,
        )
    });
    let options = TessellationOptions::default();
    for face in faces {
        assert_eq!(tessellate_face(&topology, face, options).unwrap().len(), 2);
    }
    let output = tessellate_brep(&topology, options).unwrap();
    assert_eq!(output.triangles.len(), 4);
    assert_eq!(output.vertices.len(), 12, "原输出按三角形重复存点");
    assert_eq!(
        output.triangle_faces.as_slice(),
        &[faces[0], faces[0], faces[1], faces[1]]
    );
    // 当前API没有total limit；此项只观察局部2+2与全体4，不伪造不存在的预算红测。
}
