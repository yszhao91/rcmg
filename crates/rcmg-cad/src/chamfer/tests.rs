use super::*;
use rcmg_core::XYZ;

fn corner() -> (XYZ<f32>, XYZ<f32>, XYZ<f32>) {
    (
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
    )
}

#[test]
fn modes_resolve_distinct_distances() {
    let (previous, corner, next) = corner();
    let symmetric = chamfer_edge(previous, corner, next, &ChamferParams::default()).unwrap();
    assert!((symmetric[1].x - 0.9).abs() < 1.0e-5);
    assert!((symmetric[2].y - 0.1).abs() < 1.0e-5);

    let asymmetric = ChamferParams {
        mode: ChamferMode::Asymmetric { distance2: 0.2 },
        ..ChamferParams::default()
    };
    assert!((chamfer_edge(previous, corner, next, &asymmetric).unwrap()[2].y - 0.2).abs() < 1.0e-5);

    let angle = ChamferParams {
        mode: ChamferMode::Angle { angle_degrees: 45.0 },
        ..ChamferParams::default()
    };
    assert!((chamfer_edge(previous, corner, next, &angle).unwrap()[2].y - 0.1).abs() < 1.0e-5);
}

#[test]
fn offset_mode_uses_three_dimensional_corner_plane() {
    let params = ChamferParams {
        mode: ChamferMode::Offset { offset: 0.05 },
        ..ChamferParams::default()
    };
    let profile = chamfer_edge(
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 1.0),
        &params,
    )
    .expect("XZ 平面偏移倒角应成功");
    assert!(profile[1].z != 0.0 || profile[1].x != 0.9);
}

#[test]
fn distances_cannot_exceed_adjacent_edges() {
    let (previous, corner, next) = corner();
    let params = ChamferParams { distance: 1.0, ..ChamferParams::default() };
    assert!(chamfer_edge(previous, corner, next, &params).is_err());
}

#[test]
fn invalid_parameters_and_degenerate_geometry_are_rejected() {
    let (previous, corner, next) = corner();
    for params in [
        ChamferParams { distance: f32::NAN, ..ChamferParams::default() },
        ChamferParams { segments: 0, ..ChamferParams::default() },
        ChamferParams { mode: ChamferMode::Angle { angle_degrees: 90.0 }, ..ChamferParams::default() },
        ChamferParams { mode: ChamferMode::Asymmetric { distance2: 0.0 }, ..ChamferParams::default() },
    ] {
        assert!(chamfer_edge(previous, corner, next, &params).is_err());
    }
    assert!(chamfer_edge(previous, corner, previous, &ChamferParams::default()).is_err());
}

#[test]
fn explicit_corner_selection_preserves_source_references() {
    let vertices = [corner().0, corner().1, corner().2];
    let source = ChamferCorner { previous: 0, corner: 1, next: 2 };
    let results = chamfer_corners(&vertices, &[source], &ChamferParams::default()).unwrap();
    assert_eq!(results[0].source, source);
    assert_eq!(results[0].profile.len(), 4);
}

#[test]
fn edge_compatibility_adapter_resolves_real_adjacency() {
    let vertices = [corner().0, corner().1, corner().2];
    let profile = chamfer_edges(&vertices, &[(0, 1), (1, 2)], &ChamferParams::default())
        .expect("相连边应解析为一个角点");
    assert_eq!(profile.len(), 4);
}

#[test]
fn branch_and_isolated_edges_are_rejected() {
    let vertices = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(1.0, -1.0, 0.0),
    ];
    assert!(chamfer_edges(&vertices, &[(0, 1)], &ChamferParams::default()).is_err());
    assert!(chamfer_edges(&vertices, &[(0, 1), (1, 2), (1, 3)], &ChamferParams::default()).is_err());
}

#[test]
fn closed_face_returns_two_points_per_corner() {
    let face = [
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    ];
    assert_eq!(face_chamfer(&face, &ChamferParams::default()).unwrap().len(), 8);
}
