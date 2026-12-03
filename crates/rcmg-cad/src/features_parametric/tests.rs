use super::*;
use crate::parametric::{Feature, FeatureContext, ParameterTable};
use rcmg_core::XYZ;

#[test]
fn parameterized_extrude_uses_shared_concave_cap_kernel() {
    let feature = ExtrudeFeature::new("凹拉伸".into(), vec![
        XYZ::new(0.0, 0.0, 0.0), XYZ::new(2.0, 0.0, 0.0),
        XYZ::new(2.0, 1.0, 0.0), XYZ::new(1.0, 0.5, 0.0), XYZ::new(0.0, 1.0, 0.0),
    ], 1.0);
    let parameters = ParameterTable::new();
    let context = FeatureContext { dependencies: &[], parameters: &parameters };
    assert_eq!(feature.compute(&context).unwrap().vertices.len(), 10);
}

#[test]
fn parameterized_revolve_uses_shared_arbitrary_axis_kernel() {
    let feature = RevolveFeature::new(
        "旋转".into(),
        vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 0.0, 1.0)],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(0.0, 0.0, 1.0),
        core::f32::consts::PI,
    ).with_segments(16);
    let parameters = ParameterTable::new();
    let context = FeatureContext { dependencies: &[], parameters: &parameters };
    assert_eq!(feature.compute(&context).unwrap().vertices.len(), 34);
}
