//! 边界值与复杂拓扑测试。

use super::*;

#[test]
fn test_parse_empty_edge_loop() {
    let step = r#"
DATA;
#1 = EDGE_LOOP('empty_loop', ());
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(1).expect("Entity #1 should exist");
    match entity {
        StepEntity::EdgeLoop { edges, .. } => {
            assert_eq!(edges.len(), 0);
        }
        _ => panic!("Expected EdgeLoop entity"),
    }
}

#[test]
fn test_parse_single_face_shell() {
    let step = r#"
DATA;
#1 = ADVANCED_FACE('face1', (#10), #20, .T.);
#2 = CLOSED_SHELL('shell1', (#1));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(2).expect("Entity #2 should exist");
    match entity {
        StepEntity::ClosedShell { faces, .. } => {
            assert_eq!(faces.len(), 1);
        }
        _ => panic!("Expected ClosedShell entity"),
    }
}

#[test]
fn test_parse_negative_radius() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('center', (0.0, 0.0, 0.0));
#2 = DIRECTION('axis', (0.0, 0.0, 1.0));
#3 = AXIS2_PLACEMENT_3D('placement', #1, #2, $);
#4 = CYLINDRICAL_SURFACE('cylinder1', #3, -5.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(4).expect("Entity #4 should exist");
    match entity {
        StepEntity::CylindricalSurface { radius, .. } => {
            assert_eq!(*radius, -5.0);
        }
        _ => panic!("Expected CylindricalSurface entity"),
    }
}

#[test]
fn test_parse_zero_major_radius_torus() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('center', (0.0, 0.0, 0.0));
#2 = DIRECTION('axis', (0.0, 0.0, 1.0));
#3 = AXIS2_PLACEMENT_3D('placement', #1, #2, $);
#4 = TOROIDAL_SURFACE('torus1', #3, 0.0, 5.0);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(4).expect("Entity #4 should exist");
    match entity {
        StepEntity::ToroidalSurface {
            major_radius,
            minor_radius,
            ..
        } => {
            assert_eq!(*major_radius, 0.0);
            assert_eq!(*minor_radius, 5.0);
        }
        _ => panic!("Expected ToroidalSurface entity"),
    }
}

#[test]
fn test_parse_mixed_orientation_edges() {
    let step = r#"
DATA;
#1 = ORIENTED_EDGE('oe1', *, *, #100, .T.);
#2 = ORIENTED_EDGE('oe2', *, *, #101, .F.);
#3 = ORIENTED_EDGE('oe3', *, *, #102, .T.);
#4 = ORIENTED_EDGE('oe4', *, *, #103, .F.);
#5 = EDGE_LOOP('loop1', (#1, #2, #3, #4));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();

    let e1 = file.get_entity(1).unwrap();
    let e2 = file.get_entity(2).unwrap();

    match (e1, e2) {
        (
            StepEntity::OrientedEdge {
                orientation: o1, ..
            },
            StepEntity::OrientedEdge {
                orientation: o2, ..
            },
        ) => {
            assert!(*o1);
            assert!(!(*o2));
        }
        _ => panic!("Expected OrientedEdge entities"),
    }
}

#[test]
fn test_parse_complex_brep_structure() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('p1', (0.0, 0.0, 0.0));
#2 = VERTEX_POINT('v1', #1);
#3 = CARTESIAN_POINT('p2', (10.0, 0.0, 0.0));
#4 = VERTEX_POINT('v2', #3);
#5 = CARTESIAN_POINT('start', (0.0, 0.0, 0.0));
#6 = DIRECTION('dir', (1.0, 0.0, 0.0));
#7 = VECTOR('vec', #6, 10.0);
#8 = LINE('line1', #5, #7);
#9 = EDGE_CURVE('edge1', #2, #4, #8, .T.);
#10 = ORIENTED_EDGE('oe1', *, *, #9, .T.);
#11 = EDGE_LOOP('loop1', (#10));
#12 = FACE_OUTER_BOUND('fob1', #11, .T.);
#13 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#14 = DIRECTION('normal', (0.0, 0.0, 1.0));
#15 = AXIS2_PLACEMENT_3D('placement', #13, #14, $);
#16 = PLANE('plane1', #15);
#17 = ADVANCED_FACE('face1', (#12), #16, .T.);
#18 = CLOSED_SHELL('shell1', (#17));
#19 = MANIFOLD_SOLID_BREP('solid1', #18);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();

    // 验证整个 B-Rep 结构
    let solid = file.get_entity(19).unwrap();
    match solid {
        StepEntity::ManifoldSolidBrep { outer, .. } => {
            assert_eq!(*outer, 18);
        }
        _ => panic!("Expected ManifoldSolidBrep entity"),
    }

    let shell = file.get_entity(18).unwrap();
    match shell {
        StepEntity::ClosedShell { faces, .. } => {
            assert_eq!(faces.len(), 1);
            assert_eq!(faces[0], 17);
        }
        _ => panic!("Expected ClosedShell entity"),
    }
}
