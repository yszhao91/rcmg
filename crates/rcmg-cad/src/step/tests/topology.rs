//! B-Rep 拓扑实体解析测试。

use super::*;

#[test]
fn test_parse_vertex_point() {
    let step = r#"
DATA;
#1 = CARTESIAN_POINT('p1', (1.0, 2.0, 3.0));
#2 = VERTEX_POINT('v1', #1);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(2).expect("Entity #2 should exist");
    match entity {
        StepEntity::VertexPoint { name, point } => {
            assert_eq!(name, "v1");
            assert_eq!(*point, 1);
        }
        _ => panic!("Expected VertexPoint entity"),
    }
}

#[test]
fn test_parse_edge_curve() {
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
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(9).expect("Entity #9 should exist");
    match entity {
        StepEntity::EdgeCurve {
            name,
            start_vertex,
            end_vertex,
            curve,
            same_sense,
        } => {
            assert_eq!(name, "edge1");
            assert_eq!(*start_vertex, 2);
            assert_eq!(*end_vertex, 4);
            assert_eq!(*curve, 8);
            assert!(*same_sense);
        }
        _ => panic!("Expected EdgeCurve entity"),
    }
}

#[test]
fn test_parse_oriented_edge() {
    let step = r#"
DATA;
#1 = ORIENTED_EDGE('oe1', *, *, #100, .F.);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(1).expect("Entity #1 should exist");
    match entity {
        StepEntity::OrientedEdge {
            name,
            edge,
            orientation,
        } => {
            assert_eq!(name, "oe1");
            assert_eq!(*edge, 100);
            assert!(!(*orientation));
        }
        _ => panic!("Expected OrientedEdge entity"),
    }
}

#[test]
fn test_parse_edge_loop() {
    let step = r#"
DATA;
#1 = ORIENTED_EDGE('oe1', *, *, #100, .T.);
#2 = ORIENTED_EDGE('oe2', *, *, #101, .T.);
#3 = ORIENTED_EDGE('oe3', *, *, #102, .T.);
#4 = EDGE_LOOP('loop1', (#1, #2, #3));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(4).expect("Entity #4 should exist");
    match entity {
        StepEntity::EdgeLoop { name, edges } => {
            assert_eq!(name, "loop1");
            assert_eq!(edges.len(), 3);
            assert_eq!(edges[0], 1);
            assert_eq!(edges[1], 2);
            assert_eq!(edges[2], 3);
        }
        _ => panic!("Expected EdgeLoop entity"),
    }
}

#[test]
fn test_parse_face_bound() {
    let step = r#"
DATA;
#1 = EDGE_LOOP('loop1', (#10, #11, #12));
#2 = FACE_BOUND('fb1', #1, .T.);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(2).expect("Entity #2 should exist");
    match entity {
        StepEntity::FaceBound {
            name,
            bound,
            orientation,
        } => {
            assert_eq!(name, "fb1");
            assert_eq!(*bound, 1);
            assert!(*orientation);
        }
        _ => panic!("Expected FaceBound entity"),
    }
}

#[test]
fn test_parse_face_outer_bound() {
    let step = r#"
DATA;
#1 = EDGE_LOOP('loop1', (#10, #11, #12, #13));
#2 = FACE_OUTER_BOUND('fob1', #1, .T.);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(2).expect("Entity #2 should exist");
    match entity {
        StepEntity::FaceOuterBound {
            name,
            bound,
            orientation,
        } => {
            assert_eq!(name, "fob1");
            assert_eq!(*bound, 1);
            assert!(*orientation);
        }
        _ => panic!("Expected FaceOuterBound entity"),
    }
}

#[test]
fn test_parse_advanced_face() {
    let step = r#"
DATA;
#1 = FACE_OUTER_BOUND('fob1', #10, .T.);
#2 = FACE_BOUND('fb1', #11, .T.);
#3 = CARTESIAN_POINT('origin', (0.0, 0.0, 0.0));
#4 = DIRECTION('normal', (0.0, 0.0, 1.0));
#5 = DIRECTION('ref', (1.0, 0.0, 0.0));
#6 = AXIS2_PLACEMENT_3D('placement', #3, #4, #5);
#7 = PLANE('plane1', #6);
#8 = ADVANCED_FACE('face1', (#1, #2), #7, .T.);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(8).expect("Entity #8 should exist");
    match entity {
        StepEntity::AdvancedFace {
            name,
            bounds,
            surface,
            same_sense,
        } => {
            assert_eq!(name, "face1");
            assert_eq!(bounds.len(), 2);
            assert_eq!(bounds[0], 1);
            assert_eq!(bounds[1], 2);
            assert_eq!(*surface, 7);
            assert!(*same_sense);
        }
        _ => panic!("Expected AdvancedFace entity"),
    }
}

#[test]
fn test_parse_closed_shell() {
    let step = r#"
DATA;
#1 = ADVANCED_FACE('face1', (#10), #20, .T.);
#2 = ADVANCED_FACE('face2', (#11), #21, .T.);
#3 = ADVANCED_FACE('face3', (#12), #22, .T.);
#4 = CLOSED_SHELL('shell1', (#1, #2, #3));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(4).expect("Entity #4 should exist");
    match entity {
        StepEntity::ClosedShell { name, faces } => {
            assert_eq!(name, "shell1");
            assert_eq!(faces.len(), 3);
            assert_eq!(faces[0], 1);
            assert_eq!(faces[1], 2);
            assert_eq!(faces[2], 3);
        }
        _ => panic!("Expected ClosedShell entity"),
    }
}

#[test]
fn test_parse_open_shell() {
    let step = r#"
DATA;
#1 = ADVANCED_FACE('face1', (#10), #20, .T.);
#2 = ADVANCED_FACE('face2', (#11), #21, .T.);
#3 = OPEN_SHELL('shell1', (#1, #2));
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(3).expect("Entity #3 should exist");
    match entity {
        StepEntity::OpenShell { name, faces } => {
            assert_eq!(name, "shell1");
            assert_eq!(faces.len(), 2);
            assert_eq!(faces[0], 1);
            assert_eq!(faces[1], 2);
        }
        _ => panic!("Expected OpenShell entity"),
    }
}

#[test]
fn test_parse_manifold_solid_brep() {
    let step = r#"
DATA;
#1 = CLOSED_SHELL('shell1', (#10, #11, #12, #13, #14, #15));
#2 = MANIFOLD_SOLID_BREP('solid1', #1);
ENDSEC;
"#;

    let file = StepFile::parse(step).unwrap();
    let entity = file.get_entity(2).expect("Entity #2 should exist");
    match entity {
        StepEntity::ManifoldSolidBrep { name, outer } => {
            assert_eq!(name, "solid1");
            assert_eq!(*outer, 1);
        }
        _ => panic!("Expected ManifoldSolidBrep entity"),
    }
}
