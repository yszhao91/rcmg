//! 基础几何实体解析测试。

use super::*;

#[test]
fn test_parse_cartesian_point() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = CARTESIAN_POINT('point1', (1.0, 2.0, 3.0));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 2);

    let point = file.get_point(1).unwrap();
    assert_eq!(point, XYZ::new(0.0, 0.0, 0.0));

    let point = file.get_point(2).unwrap();
    assert_eq!(point, XYZ::new(1.0, 2.0, 3.0));
}

#[test]
fn test_parse_direction() {
    let step = r#"
DATA;
#1 = DIRECTION('x-axis', (1.0, 0.0, 0.0));
#2 = DIRECTION('y-axis', (0.0, 1.0, 0.0));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 2);

    let dir = file.get_direction(1).unwrap();
    assert_eq!(dir, XYZ::new(1.0, 0.0, 0.0));
}

#[test]
fn test_parse_vector() {
    let step = r#"
DATA;
#1 = DIRECTION('x-axis', (1.0, 0.0, 0.0));
#2 = VECTOR('vec1', #1, 5.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 2);

    let entity = file.get_entity(2).expect("Entity #2 should exist");
    match entity {
        StepEntity::Vector {
            direction,
            magnitude,
            ..
        } => {
            assert_eq!(*direction, 1);
            assert_eq!(*magnitude, 5.0);
        }
        _ => panic!("Expected Vector entity, got {:?}", entity),
    }
}

#[test]
fn test_parse_line() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('x-axis', (1.0, 0.0, 0.0));
#3 = VECTOR('vec1', #2, 1.0);
#4 = LINE('line1', #1, #3);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 4);

    let entity = file.get_entity(4).expect("Entity #4 should exist");
    match entity {
        StepEntity::Line {
            point, direction, ..
        } => {
            assert_eq!(*point, 1);
            assert_eq!(*direction, 3);
        }
        _ => panic!("Expected Line entity, got {:?}", entity),
    }
}

#[test]
fn test_parse_circle() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('z-axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('x-axis', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = CIRCLE('circle1', #4, 10.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 5);

    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::Circle { axis, radius, .. } => {
            assert_eq!(*axis, 4);
            assert_eq!(*radius, 10.0);
        }
        _ => panic!("Expected Circle entity, got {:?}", entity),
    }
}

#[test]
fn test_parse_axis2_placement_3d() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('z-axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('x-axis', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 4);

    let entity = file.get_entity(4).expect("Entity #4 should exist");
    match entity {
        StepEntity::Axis2Placement3D {
            location,
            axis,
            ref_direction,
            ..
        } => {
            assert_eq!(*location, 1);
            assert_eq!(*axis, Some(2));
            assert_eq!(*ref_direction, Some(3));
        }
        _ => panic!("Expected Axis2Placement3D entity, got {:?}", entity),
    }
}

#[test]
fn test_invalid_reference() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert!(file.get_point(999).is_err());
}

#[test]
fn test_empty_file() {
    let step = r#"
DATA;
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 0);
}

#[test]
fn test_parse_negative_coordinates() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('negative', (-1.0, -2.0, -3.0));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let point = file.get_point(1).unwrap();
    assert_eq!(point, XYZ::new(-1.0, -2.0, -3.0));
}

#[test]
fn test_parse_zero_radius_circle() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('z-axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('x-axis', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = CIRCLE('zero-circle', #4, 0.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::Circle { radius, .. } => {
            assert_eq!(*radius, 0.0);
        }
        _ => panic!("Expected Circle entity, got {:?}", entity),
    }
}

#[test]
fn test_parse_large_coordinates() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('large', (1000000.0, 2000000.0, 3000000.0));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let point = file.get_point(1).unwrap();
    assert_eq!(point, XYZ::new(1000000.0, 2000000.0, 3000000.0));
}

#[test]
fn test_parse_non_normalized_direction() {
    let step = r#"
DATA;
#1 = DIRECTION('non-normalized', (3.0, 4.0, 0.0));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let dir = file.get_direction(1).unwrap();
    // 应该存储原始值，不自动归一化
    assert_eq!(dir, XYZ::new(3.0, 4.0, 0.0));
}

#[test]
fn test_parse_axis_without_ref_direction() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('z-axis', (0.0, 0.0, 1.0));
#3 = AXIS2_PLACEMENT_3D('placement', #1, #2, $);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(3).expect("Entity #3 should exist");
    match entity {
        StepEntity::Axis2Placement3D { ref_direction, .. } => {
            assert_eq!(*ref_direction, None);
        }
        _ => panic!("Expected Axis2Placement3D entity, got {:?}", entity),
    }
}

#[test]
fn test_parse_multiple_circles() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('z-axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('x-axis', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = CIRCLE('circle1', #4, 5.0);
#6 = CIRCLE('circle2', #4, 10.0);
#7 = CIRCLE('circle3', #4, 15.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert_eq!(file.entities().len(), 7);
}

#[test]
fn test_parse_scientific_notation() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('scientific', (1.0E-6, 2.0E3, 3.0E+2));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let point = file.get_point(1).unwrap();
    assert!((point.x - 1.0e-6).abs() < 1e-10);
    assert!((point.y - 2000.0).abs() < 1e-6);
    assert!((point.z - 300.0).abs() < 1e-6);
}

#[test]
fn test_get_nonexistent_entity_types() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    assert!(file.get_direction(1).is_err());
    assert!(file.get_entity(999).is_none());
}
