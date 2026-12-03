//! 解析曲面与样条实体测试。

use super::*;

#[test]
fn test_parse_plane_surface() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 5.0));
#2 = DIRECTION('normal', (0.0, 0.0, 1.0));
#3 = DIRECTION('ref', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = PLANE('plane1', #4);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::Plane { name, position } => {
            assert_eq!(name, "plane1");
            assert_eq!(*position, 4);
        }
        _ => panic!("Expected Plane entity"),
    }
}

#[test]
fn test_parse_cylindrical_surface() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#2 = DIRECTION('axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('ref', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = CYLINDRICAL_SURFACE('cylinder1', #4, 5.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::CylindricalSurface {
            name,
            position,
            radius,
        } => {
            assert_eq!(name, "cylinder1");
            assert_eq!(*position, 4);
            assert_eq!(*radius, 5.0);
        }
        _ => panic!("Expected CylindricalSurface entity"),
    }
}

#[test]
fn test_parse_spherical_surface() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('center', (10.0, 20.0, 30.0));
#2 = DIRECTION('axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('ref', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = SPHERICAL_SURFACE('sphere1', #4, 15.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::SphericalSurface {
            name,
            position,
            radius,
        } => {
            assert_eq!(name, "sphere1");
            assert_eq!(*position, 4);
            assert_eq!(*radius, 15.0);
        }
        _ => panic!("Expected SphericalSurface entity"),
    }
}

#[test]
fn test_parse_conical_surface() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('apex', (0.0, 0.0, 0.0));
#2 = DIRECTION('axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('ref', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = CONICAL_SURFACE('cone1', #4, 10.0, 0.523599);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::ConicalSurface {
            name,
            position,
            radius,
            semi_angle,
        } => {
            assert_eq!(name, "cone1");
            assert_eq!(*position, 4);
            assert_eq!(*radius, 10.0);
            assert!((semi_angle - core::f32::consts::FRAC_PI_6).abs() < 1e-6);
        }
        _ => panic!("Expected ConicalSurface entity"),
    }
}

#[test]
fn test_parse_toroidal_surface() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('center', (0.0, 0.0, 0.0));
#2 = DIRECTION('axis', (0.0, 0.0, 1.0));
#3 = DIRECTION('ref', (1.0, 0.0, 0.0));
#4 = AXIS2_PLACEMENT_3D('placement', #1, #2, #3);
#5 = TOROIDAL_SURFACE('torus1', #4, 20.0, 5.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::ToroidalSurface {
            name,
            position,
            major_radius,
            minor_radius,
        } => {
            assert_eq!(name, "torus1");
            assert_eq!(*position, 4);
            assert_eq!(*major_radius, 20.0);
            assert_eq!(*minor_radius, 5.0);
        }
        _ => panic!("Expected ToroidalSurface entity"),
    }
}

#[test]
fn test_parse_bspline_curve() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('p0', (0.0, 0.0, 0.0));
#2 = CARTESIAN_POINT('p1', (1.0, 2.0, 0.0));
#3 = CARTESIAN_POINT('p2', (3.0, 3.0, 0.0));
#4 = CARTESIAN_POINT('p3', (4.0, 1.0, 0.0));
#5 = B_SPLINE_CURVE_WITH_KNOTS('bspline1', 3, (#1, #2, #3, #4), .UNSPECIFIED., .F., .F., (4, 4), (0.0, 1.0), .UNSPECIFIED.);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::BSplineCurve {
            name,
            degree,
            control_points,
            knots,
            multiplicities,
            ..
        } => {
            assert_eq!(name, "bspline1");
            assert_eq!(*degree, 3);
            assert_eq!(control_points.len(), 4);
            assert_eq!(knots.len(), 2);
            assert_eq!(knots[0], 0.0);
            assert_eq!(knots[1], 1.0);
            assert_eq!(multiplicities.len(), 2);
            assert_eq!(multiplicities[0], 4);
            assert_eq!(multiplicities[1], 4);
        }
        _ => panic!("Expected BSplineCurve entity"),
    }
}

#[test]
fn test_parse_bspline_surface() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('p00', (0.0, 0.0, 0.0));
#2 = CARTESIAN_POINT('p01', (0.0, 1.0, 0.0));
#3 = CARTESIAN_POINT('p10', (1.0, 0.0, 0.0));
#4 = CARTESIAN_POINT('p11', (1.0, 1.0, 1.0));
#5 = B_SPLINE_SURFACE_WITH_KNOTS('bsurf1', 1, 1, ((#1, #2), (#3, #4)), .UNSPECIFIED., .F., .F., .F., (2, 2), (2, 2), (0.0, 1.0), (0.0, 1.0), .UNSPECIFIED.);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(5).expect("Entity #5 should exist");
    match entity {
        StepEntity::BSplineSurface {
            name,
            u_degree,
            v_degree,
            control_points,
            u_knots,
            v_knots,
            u_multiplicities,
            v_multiplicities,
        } => {
            assert_eq!(name, "bsurf1");
            assert_eq!(*u_degree, 1);
            assert_eq!(*v_degree, 1);
            assert_eq!(control_points.len(), 2); // 2 rows
            assert_eq!(control_points[0].len(), 2); // 2 columns
            assert_eq!(u_knots.len(), 2);
            assert_eq!(v_knots.len(), 2);
            assert_eq!(u_multiplicities[0], 2);
            assert_eq!(v_multiplicities[0], 2);
        }
        _ => panic!("Expected BSplineSurface entity"),
    }
}
