use alloc::vec;

use rcmg_core::XYZ;
use rcmg_topo::FaceId;

use super::{
    CylindricalFeatureKind, RecognizedCylindricalFeature, is_hole_candidate,
};

fn internal_bore() -> RecognizedCylindricalFeature {
    RecognizedCylindricalFeature {
        kind: CylindricalFeatureKind::InternalBore,
        lateral_faces: vec![FaceId(1)],
        opening_faces: vec![],
        cap_faces: vec![],
        origin: XYZ::new(0.0, 0.0, 0.0),
        axis: XYZ::new(0.0, 0.0, 1.0),
        radius: 4.0,
        minimum: 0.0,
        maximum: 5.0,
        minimum_open: false,
        maximum_open: false,
    }
}

#[test]
fn unproven_internal_bore_is_not_a_hole_candidate() {
    assert!(!is_hole_candidate(&internal_bore()));
}

#[test]
fn internal_bore_with_opening_evidence_is_a_hole_candidate() {
    let mut feature = internal_bore();
    feature.opening_faces.push(FaceId(2));
    feature.minimum_open = true;

    assert!(is_hole_candidate(&feature));
}
