//! 严格索引重建保源面；显式清理只删真退化并原子拒绝非法网格。
use rcmg_core::XYZ;
use rcmg_spatial::Triangle;
use rcmg_topo::{TopologyBuilder, TopologyMesh, TopologyRebuildError};

fn triangle(scale: f32) -> Triangle {
    Triangle::new(
        XYZ::ZERO,
        XYZ::new(scale, 0.0, 0.0),
        XYZ::new(0.0, scale, 0.0),
    )
}

fn collinear() -> Triangle {
    Triangle::new(XYZ::ZERO, XYZ::X, XYZ::new(2.0, 0.0, 0.0))
}

#[test]
fn positive_area_is_preserved_across_scales_and_coordinate_planes() {
    // 面积平方可下溢/上溢，但三个解析非共线点仍构成合法面。
    for scale in [1e-16_f32, 1e-3, 1.0, 1e30] {
        for axes in [[0, 1], [0, 2], [1, 2]] {
            let mut a = [0.0; 3];
            let mut b = [0.0; 3];
            a[axes[0]] = scale;
            b[axes[1]] = scale;
            let source = Triangle::new(
                XYZ::ZERO,
                XYZ::new(a[0], a[1], a[2]),
                XYZ::new(b[0], b[1], b[2]),
            );
            let mesh = TopologyBuilder::new(1e-18).rebuild(&[source]).unwrap();
            assert_eq!(mesh.faces.len(), 1);
            assert_eq!(mesh.to_triangles()[0].vertices, source.vertices);
        }
    }
}

#[test]
fn source_order_duplicates_and_opposite_winding_are_not_hidden_cleanup() {
    let first = triangle(1.0);
    let [a, b, c] = first.vertices;
    let reversed = Triangle::new(a, c, b);
    let source = [first, first, reversed, triangle(2.0)];
    let mesh = TopologyBuilder::default().rebuild(&source).unwrap();
    assert_eq!(mesh.faces.len(), source.len());
    for (actual, expected) in mesh.to_triangles().iter().zip(source) {
        assert_eq!(actual.vertices, expected.vertices);
    }
}

#[test]
fn invalid_tolerance_is_explicit_even_for_empty_input() {
    for tolerance in [
        0.0,
        -1.0,
        f32::NAN,
        f32::INFINITY,
        f32::MIN_POSITIVE,
        f32::MAX,
    ] {
        assert!(matches!(
            TopologyBuilder::new(tolerance).rebuild(&[]),
            Err(TopologyRebuildError::InvalidTolerance)
        ));
    }
    let empty = TopologyBuilder::default().rebuild(&[]).unwrap();
    assert!(empty.vertices.is_empty() && empty.faces.is_empty());
}

#[test]
fn nonfinite_and_truly_degenerate_source_faces_are_rejected() {
    assert!(matches!(
        TopologyBuilder::default().rebuild(&[collinear()]),
        Err(TopologyRebuildError::DegenerateInput { face: 0 })
    ));
    for value in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let source = Triangle::new(XYZ::ZERO, XYZ::X, XYZ::new(0.0, 1.0, value));
        assert!(matches!(
            TopologyBuilder::default().rebuild(&[source]),
            Err(TopologyRebuildError::NonFiniteVertex { face: 0 })
        ));
    }
}

#[test]
fn welded_collapse_reports_loss_instead_of_publishing_partial_faces() {
    let source = [triangle(1.0), triangle(1e-5)];
    assert!(matches!(
        TopologyBuilder::new(1e-4).rebuild(&source),
        Err(TopologyRebuildError::WeldCollapsed {
            input_faces: 2,
            output_faces: 1
        })
    ));
}

#[test]
fn distinct_welded_corner_indices_can_still_be_geometrically_degenerate() {
    let source = [
        Triangle::new(XYZ::X, XYZ::new(5.0, 0.0, 0.0), XYZ::new(5.0, 5.0, 0.0)),
        Triangle::new(XYZ::ZERO, XYZ::new(1.0, 5e-5, 0.0), XYZ::new(2.0, 0.0, 0.0)),
    ];
    assert!(matches!(
        TopologyBuilder::new(1e-4).rebuild(&source),
        Err(TopologyRebuildError::WeldDegenerate { face: 1 })
    ));
}

#[test]
fn explicit_cleanup_counts_only_true_zero_area_faces() {
    let source = [triangle(1e-16), collinear(), triangle(1e30)];
    let mut mesh = TopologyMesh::from_triangles(&source, 1e-18);
    assert_eq!(mesh.faces.len(), 3);
    assert_eq!(mesh.remove_degenerate_faces().unwrap(), 1);
    let remaining = mesh.to_triangles();
    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0].vertices, source[0].vertices);
    assert_eq!(remaining[1].vertices, source[2].vertices);
    assert_eq!(mesh.remove_degenerate_faces().unwrap(), 0);
}

#[test]
fn explicit_cleanup_is_atomic_when_a_later_face_has_an_invalid_reference() {
    let mut mesh = TopologyMesh::from_triangles(&[collinear(), triangle(1.0)], 1e-6);
    let missing = mesh.vertices.len();
    mesh.faces[1].vertices[2] = missing;
    let before = mesh.faces.clone();
    assert!(matches!(
        mesh.remove_degenerate_faces(),
        Err(TopologyRebuildError::InvalidVertexIndex { face: 1, vertex }) if vertex == missing
    ));
    assert_eq!(mesh.faces, before);
}

#[test]
fn explicit_cleanup_is_atomic_when_a_later_face_has_a_nonfinite_point() {
    let mut mesh = TopologyMesh::from_triangles(&[collinear(), triangle(1.0)], 1e-6);
    let corner = mesh.faces[1].vertices[2];
    mesh.vertices[corner].y = f32::NAN;
    let before = mesh.faces.clone();
    assert!(matches!(
        mesh.remove_degenerate_faces(),
        Err(TopologyRebuildError::NonFiniteVertex { face: 1 })
    ));
    assert_eq!(mesh.faces, before);
}
