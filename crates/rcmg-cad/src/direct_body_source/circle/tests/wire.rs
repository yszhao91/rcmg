use super::super::super::{DirectBodyEdge, DirectBodyFace, DirectBodyPCurve};
use super::*;
#[test]
fn legacy_edge_face_pcurve_wire_bytes_and_unknown_fields_stay_strict() {
    let edge = r#"{"id":"e","start_vertex":"a","end_vertex":"b","line_start":[0.0,0.0,0.0],"line_end":[1.0,0.0,0.0],"parameter_range":[0.0,1.0],"degenerate":false}"#;
    let face = r#"{"id":"f","plane":{"origin":[0.0,0.0,0.0],"u_axis":[1.0,0.0,0.0],"v_axis":[0.0,1.0,0.0]},"outer_loop":"l","inner_loops":[],"reversed":false}"#;
    let uv = r#"{"face_id":"f","loop_id":"l","edge_index":0,"edge_id":"e","origin":[0.0,0.0],"direction":[1.0,0.0],"parameter_range":[0.0,1.0]}"#;
    let e: DirectBodyEdge = serde_json::from_str(edge).unwrap();
    assert_eq!(serde_json::to_string(&e).unwrap(), edge);
    let f: DirectBodyFace = serde_json::from_str(face).unwrap();
    assert_eq!(serde_json::to_string(&f).unwrap(), face);
    let p: DirectBodyPCurve = serde_json::from_str(uv).unwrap();
    assert_eq!(serde_json::to_string(&p).unwrap(), uv);
    let mut mixed: serde_json::Value = serde_json::from_str(edge).unwrap();
    mixed["curve_id"] = "circle".into();
    assert!(serde_json::from_value::<DirectBodyEdge>(mixed).is_err());
    let mut mixed: serde_json::Value = serde_json::from_str(face).unwrap();
    mixed["surface"] =
        serde_json::json!({"kind":"curve_extrusion","curve_id":"circle","direction":[0,0,1]});
    assert!(serde_json::from_value::<DirectBodyFace>(mixed).is_err());
    let mut mixed: serde_json::Value = serde_json::from_str(uv).unwrap();
    mixed["projection"] = "native_planar".into();
    assert!(serde_json::from_value::<DirectBodyPCurve>(mixed).is_err());
}
#[test]
fn analytic_source_roundtrips_without_changing_old_versions_or_accepting_orphans() {
    let source = create_planar_circle(request(), &mut allocate()).unwrap();
    let bytes = serde_json::to_vec(&source).unwrap();
    let reopened: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(serde_json::to_vec(&reopened).unwrap(), bytes);
    assert_eq!(reopened, source);
    reopened.to_brep().unwrap();
    for angles in [[-1., 1.], [0., core::f32::consts::TAU * 1000.], [1., 2.]] {
        let mut bad = source.clone();
        let support = &mut bad.analytic_curves.as_mut().unwrap()[0];
        support.start_angle = angles[0];
        support.end_angle = angles[1];
        assert!(bad.to_brep().is_err(), "首片不得猜测非canonical支撑相位");
    }
    let mut missing = source.clone();
    missing.analytic_curves = None;
    assert!(missing.to_brep().is_err());
    let mut bad = source.clone();
    bad.version = 2;
    assert!(bad.to_brep().is_err());
    let mut bad = source.clone();
    bad.analytic_curves.as_mut().unwrap()[0].id = "missing".into();
    assert!(bad.to_brep().is_err());
    let mut bad = source.clone();
    let mut orphan = bad.analytic_curves.as_ref().unwrap()[0].clone();
    orphan.id = "orphan".into();
    bad.analytic_curves.as_mut().unwrap().push(orphan);
    assert!(bad.to_brep().is_err());
    let mut allocator = allocate();
    let old = super::super::super::create_planar_face(
        super::super::super::PlanarFaceRequest {
            plane: request().plane,
            outer: &[[0., 0.], [1., 0.], [1., 1.], [0., 1.]],
            holes: &[],
            tolerance: 1e-5,
        },
        &mut allocator,
    )
    .unwrap();
    for version in [1, 2] {
        let mut legacy = old.clone();
        legacy.version = version;
        if version == 1 {
            legacy.roots = None;
        }
        let bytes = serde_json::to_vec(&legacy).unwrap();
        assert!(
            !String::from_utf8(bytes.clone())
                .unwrap()
                .contains("analytic_curves")
        );
        let value: DirectBodySource = serde_json::from_slice(&bytes).unwrap();
        value.to_brep().unwrap();
        assert_eq!(serde_json::to_vec(&value).unwrap(), bytes);
    }
}
