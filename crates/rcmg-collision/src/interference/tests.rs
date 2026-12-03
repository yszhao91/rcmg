use alloc::vec;

use rcmg_core::XYZ;

use super::{ClearanceAnalysis, InterferenceChecker, SpatialAnalysisError};

#[test]
fn separated_triangles_have_no_interference() {
    let checker = InterferenceChecker::new(1e-6);
    let first = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];
    let second = vec![
        XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(3.0, 0.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0),
    ];
    let result = checker
        .check(&first, &[0, 1, 2], &second, &[0, 1, 2])
        .unwrap();
    assert!(!result.has_interference);
    assert!(result.interfering_pairs.is_empty());
}

#[test]
fn crossing_triangles_are_reported() {
    let checker = InterferenceChecker::new(1e-6);
    let first = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.5, 1.0, 0.0),
    ];
    let second = vec![
        XYZ::new(0.5, 0.5, -0.1),
        XYZ::new(0.5, 0.5, 0.1),
        XYZ::new(1.5, 0.5, 0.0),
    ];
    let result = checker
        .check(&first, &[0, 1, 2], &second, &[0, 1, 2])
        .unwrap();
    assert!(result.has_interference);
    assert_eq!(result.interfering_pairs, vec![(0, 0)]);
}

#[test]
fn clearance_refines_vertex_distance_to_triangle_surface() {
    let analyzer = ClearanceAnalysis::new(16);
    let first = vec![
        XYZ::new(4.0, 4.0, 1.0),
        XYZ::new(4.2, 4.0, 1.0),
        XYZ::new(4.0, 4.2, 1.0),
    ];
    let second = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(10.0, 0.0, 0.0),
        XYZ::new(0.0, 10.0, 0.0),
    ];
    let result = analyzer
        .analyze(&first, &[0, 1, 2], &second, &[0, 1, 2])
        .unwrap();
    assert!((result.min_clearance - 1.0).abs() < 1.0e-4);
    assert!(result.closest_points.is_some());
}

#[test]
fn invalid_mesh_is_not_silently_treated_as_separated() {
    let checker = InterferenceChecker::new(1e-6);
    let vertices = vec![XYZ::ZERO];
    let error = checker
        .check(&vertices, &[1, 1, 1], &vertices, &[0, 0, 0])
        .unwrap_err();
    assert!(matches!(
        error,
        SpatialAnalysisError::VertexIndexOutOfBounds { mesh: 1, .. }
    ));
}
