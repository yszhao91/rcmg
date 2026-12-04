use super::*;
use approx::assert_relative_eq;

#[test]
fn test_linear_pattern_1d() {
    let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

    let params = LinearPatternParams {
        count_x: 3,
        count_y: 1,
        count_z: 1,
        spacing_x: 1.0,
        spacing_y: 0.0,
        spacing_z: 0.0,
    };

    let result = linear_pattern(&vertices, &params);
    assert!(result.is_ok());

    let patterned = result.unwrap();
    assert_eq!(patterned.len(), 3);
    assert_relative_eq!(patterned[0].x, 0.0, epsilon = 1e-5);
    assert_relative_eq!(patterned[1].x, 1.0, epsilon = 1e-5);
    assert_relative_eq!(patterned[2].x, 2.0, epsilon = 1e-5);
}

#[test]
fn test_linear_pattern_2d() {
    let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

    let params = LinearPatternParams {
        count_x: 2,
        count_y: 2,
        count_z: 1,
        spacing_x: 1.0,
        spacing_y: 1.0,
        spacing_z: 0.0,
    };

    let result = linear_pattern(&vertices, &params);
    assert!(result.is_ok());

    let patterned = result.unwrap();
    assert_eq!(patterned.len(), 4);
}

#[test]
fn test_linear_pattern_3d() {
    let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

    let params = LinearPatternParams {
        count_x: 2,
        count_y: 2,
        count_z: 2,
        spacing_x: 1.0,
        spacing_y: 1.0,
        spacing_z: 1.0,
    };

    let result = linear_pattern(&vertices, &params);
    assert!(result.is_ok());

    let patterned = result.unwrap();
    assert_eq!(patterned.len(), 8);
}

#[test]
fn test_circular_pattern() {
    let vertices = vec![XYZ::new(1.0, 0.0, 0.0)];

    let params = CircularPatternParams {
        count: 4,
        axis: XYZ::new(0.0, 0.0, 1.0),
        center: XYZ::new(0.0, 0.0, 0.0),
        total_angle: core::f32::consts::TAU,
    };

    let result = circular_pattern(&vertices, &params);
    assert!(result.is_ok());

    let patterned = result.unwrap();
    assert_eq!(patterned.len(), 4);

    // 第一个点应该在 (1, 0, 0)
    assert_relative_eq!(patterned[0].x, 1.0, epsilon = 1e-5);
    assert_relative_eq!(patterned[0].y, 0.0, epsilon = 1e-5);

    // 第二个点应该在 (0, 1, 0) 附近（90度旋转）
    assert_relative_eq!(patterned[1].x, 0.0, epsilon = 1e-5);
    assert_relative_eq!(patterned[1].y, 1.0, epsilon = 1e-5);
}

#[test]
fn test_circular_pattern_partial() {
    let vertices = vec![XYZ::new(1.0, 0.0, 0.0)];

    let params = CircularPatternParams {
        count: 3,
        axis: XYZ::new(0.0, 0.0, 1.0),
        center: XYZ::new(0.0, 0.0, 0.0),
        total_angle: core::f32::consts::PI, // 180度
    };

    let result = circular_pattern(&vertices, &params);
    assert!(result.is_ok());

    let patterned = result.unwrap();
    assert_eq!(patterned.len(), 3);
}

#[test]
fn test_path_pattern() {
    let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

    let params = PathPatternParams {
        count: 3,
        path: vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(2.0, 0.0, 0.0),
        ],
        align_to_path: false,
    };

    let result = path_pattern(&vertices, &params);
    assert!(result.is_ok());

    let patterned = result.unwrap();
    assert_eq!(patterned.len(), 3);
}

#[test]
fn test_path_pattern_insufficient_points() {
    let vertices = vec![XYZ::new(0.0, 0.0, 0.0)];

    let params = PathPatternParams {
        count: 3,
        path: vec![XYZ::new(0.0, 0.0, 0.0)],
        align_to_path: false,
    };

    let result = path_pattern(&vertices, &params);
    assert_eq!(result, Err(PatternError::InsufficientPathPoints));
}

#[test]
fn test_linear_pattern_empty_vertices() {
    let vertices: Vec<XYZ<f32>> = Vec::new();
    let params = LinearPatternParams::default();

    let result = linear_pattern(&vertices, &params);
    assert_eq!(result, Err(PatternError::InvalidGeometry));
}

#[test]
fn test_circular_pattern_empty_vertices() {
    let vertices: Vec<XYZ<f32>> = Vec::new();
    let params = CircularPatternParams::default();

    let result = circular_pattern(&vertices, &params);
    assert_eq!(result, Err(PatternError::InvalidGeometry));
}

#[test]
fn test_normalize() {
    let v = XYZ::new(3.0, 4.0, 0.0);
    let n = normalize(v);

    let len = length(n);
    assert_relative_eq!(len, 1.0, epsilon = 1e-5);
}
