//! 唯一发布身份收据的原生oracle：输入端点顺序、跨交点切分与方向翻转。
use super::*;

fn check(change: &DirectBodyLineChange) {
    assert_ne!(change.endpoint_vertices[0], change.endpoint_vertices[1]);
    let endpoints = change.endpoint_vertices.each_ref().map(|id| {
        change
            .source
            .vertices
            .iter()
            .find(|vertex| &vertex.id == id)
            .unwrap()
    });
    for vertex in endpoints {
        assert!(
            change.inserted_edges.iter().any(|id| {
                let edge = change
                    .source
                    .edges
                    .iter()
                    .find(|edge| &edge.id == id)
                    .unwrap();
                edge.start_vertex == vertex.id || edge.end_vertex == vertex.id
            }),
            "每项明确Vertex收据必须真属于本笔新边"
        );
    }
}

#[test]
fn endpoint_receipts_preserve_requested_order_for_materialized_and_split_line_sources() {
    for reverse in [false, true] {
        let mut allocate = allocator();
        let source = unit_face(&mut allocate);
        let face = source.faces[0].id.clone();
        let points = if reverse {
            [[0.75, 0.5], [0.25, 0.5]]
        } else {
            [[0.25, 0.5], [0.75, 0.5]]
        };
        let first = draw(&source, &face, points[0], points[1], &mut allocate);
        check(&first);
        for (id, uv) in first.endpoint_vertices.iter().zip(points) {
            assert_eq!(
                first
                    .source
                    .vertices
                    .iter()
                    .find(|v| &v.id == id)
                    .unwrap()
                    .position,
                [uv[0], uv[1], 0.0]
            );
        }
        let crossing = if reverse {
            [[0.5, 0.75], [0.5, 0.25]]
        } else {
            [[0.5, 0.25], [0.5, 0.75]]
        };
        let split = draw(
            &first.source,
            &face,
            crossing[0],
            crossing[1],
            &mut allocate,
        );
        assert_eq!(split.inserted_edges.len(), 2);
        check(&split);
        for (id, uv) in split.endpoint_vertices.iter().zip(crossing) {
            let vertex = split.source.vertices.iter().find(|v| &v.id == id).unwrap();
            assert_eq!(vertex.position, [uv[0], uv[1], 0.0]);
            assert_ne!(vertex.position, [0.5, 0.5, 0.0], "不能把内部交点当输入端点");
        }
    }
}

#[test]
fn boundary_endpoint_receipts_use_published_vertex_identity_even_when_arrangement_canonicalizes_point()
 {
    let mut allocate = allocator();
    let source = create_planar_face(
        PlanarFaceRequest {
            plane: DirectBodyPlane {
                origin: [0.0; 3],
                u_axis: [1.0, 0.0, 0.0],
                v_axis: [0.0, 1.0, 0.0],
            },
            outer: &[[-2.0, -1.0], [2.0, -1.0], [2.0, 1.0], [-2.0, 1.0]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocate,
    )
    .unwrap();
    let face = source.faces[0].id.clone();
    let tiny = f32::from_bits((127 - 26) << 23);
    let change = draw(&source, &face, [-2.0, tiny], [0.0, 0.0], &mut allocate);
    check(&change);
    let a = change
        .source
        .vertices
        .iter()
        .find(|v| v.id == change.endpoint_vertices[0])
        .unwrap();
    let b = change
        .source
        .vertices
        .iter()
        .find(|v| v.id == change.endpoint_vertices[1])
        .unwrap();
    assert_eq!(a.position[0], -2.0);
    assert_eq!(a.position[2], 0.0);
    assert_eq!(b.position, [0.0; 3]);
    assert!((f64::from(a.position[1]) - f64::from(tiny)).abs() <= f64::from(source.tolerance));
    change.source.to_brep().unwrap();
    // 不规定公共排列必须改变坐标；消费者始终按真实ID及实际源参数绑定，不按近坐标找人。
}
