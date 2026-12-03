use super::*;

#[test]
fn test_fillet_edge() {
    let p0 = XYZ::new(0.0, 0.0, 0.0);
    let p1 = XYZ::new(1.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 1.0, 0.0);

    let params = FilletParams::constant(0.2, 8);
    let result = fillet_edge(p0, p1, p2, &params);

    assert!(!result.is_empty());
    assert!(result.len() >= 2);
}

#[test]
fn test_chamfer_edge() {
    let p0 = XYZ::new(0.0, 0.0, 0.0);
    let p1 = XYZ::new(1.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 1.0, 0.0);

    let result = chamfer_edge(p0, p1, p2, 0.1);

    assert_eq!(result.len(), 2);
}

#[test]
fn test_asymmetric_chamfer() {
    let p0 = XYZ::new(0.0, 0.0, 0.0);
    let p1 = XYZ::new(1.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 1.0, 0.0);

    let result = asymmetric_chamfer(p0, p1, p2, 0.1, 0.2);

    assert_eq!(result.len(), 2);
}

#[test]
fn test_fillet_vertex() {
    let center = XYZ::new(0.0, 0.0, 0.0);
    let edges = vec![
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(-1.0, 0.0, 0.0),
    ];

    let params = FilletParams::constant(0.2, 4);
    let result = fillet_vertex(center, &edges, &params);

    assert_eq!(result.len(), 3);
}

#[test]
fn test_variable_radius_fillet() {
    let p0 = XYZ::new(0.0, 0.0, 0.0);
    let p1 = XYZ::new(1.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 1.0, 0.0);

    let result = variable_radius_fillet(p0, p1, p2, 0.1, 0.3, 5);

    assert!(!result.is_empty());
}

#[test]
fn test_adaptive_fillet() {
    let p0 = XYZ::new(0.0, 0.0, 0.0);
    let p1 = XYZ::new(1.0, 0.0, 0.0);
    let p2 = XYZ::new(1.0, 1.0, 0.0);

    let result = adaptive_fillet(p0, p1, p2, 0.2, 0.5, 8);

    assert!(!result.is_empty());
}

#[test]
fn test_blend_fillets() {
    let fillet1 = vec![
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.5, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
    ];

    let fillet2 = vec![
        XYZ::new(0.0, 0.1, 0.0),
        XYZ::new(0.5, 0.1, 0.0),
        XYZ::new(1.0, 0.1, 0.0),
    ];

    let result = blend_fillets(&[fillet1, fillet2], 0.5);

    assert_eq!(result.len(), 3);
}

#[test]
fn test_fillet_edge_zero_radius() {
    let p0 = XYZ::new(0.0_f32, 0.0, 0.0);
    let p1 = XYZ::new(1.0_f32, 0.0, 0.0);
    let p2 = XYZ::new(1.0_f32, 1.0, 0.0);

    let params = FilletParams::constant(0.0_f32, 8);
    let result = fillet_edge(p0, p1, p2, &params);

    assert!(!result.is_empty());
}

#[test]
fn test_fillet_edge_min_segments() {
    let p0 = XYZ::new(0.0_f32, 0.0, 0.0);
    let p1 = XYZ::new(1.0_f32, 0.0, 0.0);
    let p2 = XYZ::new(1.0_f32, 1.0, 0.0);

    let params = FilletParams::constant(0.2_f32, 1);
    let result = fillet_edge(p0, p1, p2, &params);

    assert!(!result.is_empty());
}

#[test]
fn test_chamfer_edge_zero_distance() {
    let p0 = XYZ::new(0.0_f32, 0.0, 0.0);
    let p1 = XYZ::new(1.0_f32, 0.0, 0.0);
    let p2 = XYZ::new(1.0_f32, 1.0, 0.0);

    let result = chamfer_edge(p0, p1, p2, 0.0_f32);

    assert_eq!(result.len(), 2);
}

#[test]
fn test_asymmetric_chamfer_equal_distances() {
    let p0 = XYZ::new(0.0_f32, 0.0, 0.0);
    let p1 = XYZ::new(1.0_f32, 0.0, 0.0);
    let p2 = XYZ::new(1.0_f32, 1.0, 0.0);

    let result = asymmetric_chamfer(p0, p1, p2, 0.1_f32, 0.1_f32);

    assert_eq!(result.len(), 2);
}

#[test]
fn test_fillet_vertex_empty_edges() {
    let center = XYZ::new(0.0_f32, 0.0, 0.0);
    let edges: Vec<XYZ<f32>> = vec![];

    let params = FilletParams::constant(0.2_f32, 4);
    let result = fillet_vertex(center, &edges, &params);

    assert_eq!(result.len(), 0);
}

#[test]
fn test_variable_radius_fillet_equal_radii() {
    let p0 = XYZ::new(0.0_f32, 0.0, 0.0);
    let p1 = XYZ::new(1.0_f32, 0.0, 0.0);
    let p2 = XYZ::new(1.0_f32, 1.0, 0.0);

    let result = variable_radius_fillet(p0, p1, p2, 0.2_f32, 0.2_f32, 5);

    assert!(!result.is_empty());
}

#[test]
fn test_variable_radius_fillet_zero_segments() {
    let p0 = XYZ::new(0.0_f32, 0.0, 0.0);
    let p1 = XYZ::new(1.0_f32, 0.0, 0.0);
    let p2 = XYZ::new(1.0_f32, 1.0, 0.0);

    let result = variable_radius_fillet(p0, p1, p2, 0.1_f32, 0.3_f32, 0);

    assert_eq!(result.len(), 1);
    assert_eq!(result[0], p1);
}

#[test]
fn test_blend_fillets_empty() {
    let fillets: Vec<Vec<XYZ<f32>>> = vec![];
    let result = blend_fillets(&fillets, 0.5_f32);

    assert_eq!(result.len(), 0);
}

#[test]
fn test_fillet_params_clone() {
    let params = FilletParams::constant(0.5_f32, 8);
    let cloned = params.clone();

    assert_eq!(cloned.segments, 8);
}
