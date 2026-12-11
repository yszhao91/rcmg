//! 弦高远大于薄面宽度时仍按原环定向，不把相邻平行边混认成同一来源。
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;
use rcmg_topo::tessellation::tessellate_face;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeOrientation, FaceOrientation, OrientedEdge, SurfaceGeometry,
    TessellationOptions,
};
#[test]
fn metric_plane_winding_survives_thin_features_translation_and_face_orientation() {
    for origin in [0_f32, 100.] {
        for width in [1e-3_f32, 1e-4, 2e-5] {
            for clockwise in [false, true] {
                for reversed in [false, true] {
                    let mut points = [
                        XYZ::new(origin, 0., 0.),
                        XYZ::new(origin + width, 0., 0.),
                        XYZ::new(origin + width, 1., 0.),
                        XYZ::new(origin, 1., 0.),
                    ];
                    let stored_width = points[1].x as f64 - points[0].x as f64;
                    assert!(stored_width > 0.);
                    if clockwise {
                        points.reverse();
                    }
                    let mut t = BRepTopology::new();
                    let vertices = points.iter().map(|&p| t.add_vertex(p)).collect::<Vec<_>>();
                    let ring = t.add_loop(true);
                    for i in 0..4 {
                        let j = (i + 1) % 4;
                        let e = t.add_edge(
                            vertices[i],
                            vertices[j],
                            CurveGeometry::Line {
                                start: points[i],
                                end: points[j],
                            },
                            (0., 1.),
                        );
                        t.loops[ring.0].add_edge(OrientedEdge {
                            edge_id: e,
                            orientation: EdgeOrientation::Forward,
                        });
                    }
                    let face = t.add_face(
                        SurfaceGeometry::Plane(PlaneSurface::new(
                            XYZ::new(origin, 0., 0.),
                            XYZ::new(1., 0., 0.),
                            XYZ::new(0., 1., 0.),
                        )),
                        ring,
                    );
                    if reversed {
                        t.faces[face.0].orientation = FaceOrientation::Reversed;
                    }
                    let triangles =
                        tessellate_face(&t, face, TessellationOptions::default()).unwrap();
                    let signed_area: f64 = triangles
                        .iter()
                        .map(|p| {
                            let [a, b, c] = p.map(|v| XYZ::new(v.x as f64, v.y as f64, v.z as f64));
                            (b - a).cross(c - a).z * 0.5
                        })
                        .sum();
                    let expected = stored_width * if clockwise ^ reversed { -1. } else { 1. };
                    assert!(
                        (signed_area - expected).abs() < expected.abs() * 1e-12,
                        "origin={origin}, width={width}, clockwise={clockwise}, reversed={reversed}: {signed_area} vs {expected}"
                    );
                }
            }
        }
    }
}
