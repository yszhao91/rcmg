use super::*;
use crate::features::Profile;
use crate::parametric::{Feature, FeatureContext, FeatureId, FeatureResult, ParameterTable};
use rcmg_core::XYZ;

fn cube() -> FeatureResult {
    let vertices = vec![
        XYZ::new(0.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(1.0, 1.0, 0.0), XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0), XYZ::new(1.0, 0.0, 1.0),
        XYZ::new(1.0, 1.0, 1.0), XYZ::new(0.0, 1.0, 1.0),
    ];
    let faces = [
        [0, 2, 1], [0, 3, 2], [4, 5, 6], [4, 6, 7],
        [0, 1, 5], [0, 5, 4], [1, 2, 6], [1, 6, 5],
        [2, 3, 7], [2, 7, 6], [3, 0, 4], [3, 4, 7],
    ];
    FeatureResult::new(vertices, faces.into_iter().flatten().collect())
}

#[test]
fn fillet_and_chamfer_modify_dependency_mesh() {
    let base_id = FeatureId::new(1);
    let base = cube();
    let dependencies = [(base_id, base.clone())];
    let parameters = ParameterTable::new();
    let context = FeatureContext { dependencies: &dependencies, parameters: &parameters };
    let fillet = FilletFeature::new("圆角".into(), base_id, vec![0], 0.1);
    let filleted = fillet.compute(&context).expect("参数化圆角应修改网格");
    assert!(filleted.vertices.len() > base.vertices.len());
    let chamfer = ChamferFeature::new("倒角".into(), base_id, vec![0], 0.1);
    let chamfered = chamfer.compute(&context).expect("参数化倒角应修改网格");
    assert!(chamfered.vertices.len() > base.vertices.len());
}

#[test]
fn sweep_and_loft_are_independent_feature_modules() {
    let profile = Profile::rectangle(1.0, 1.0);
    let sweep = SweepFeature::new(
        "扫掠".into(),
        profile.clone(),
        vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 0.0, 2.0)],
    );
    let loft = LoftFeature::new(
        "放样".into(),
        vec![profile.clone(), Profile { points: profile.points.iter().map(|point| *point + XYZ::new(0.0, 0.0, 2.0)).collect() }],
        false,
    );
    let parameters = ParameterTable::new();
    let context = FeatureContext { dependencies: &[], parameters: &parameters };
    assert!(!sweep.compute(&context).unwrap().vertices.is_empty());
    assert!(!loft.compute(&context).unwrap().vertices.is_empty());
}
