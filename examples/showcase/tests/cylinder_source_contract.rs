//! 真实布尔的周期壁表示，不能只在显示层按线段坐标隐藏症状。
use rcmg_cad::api::{kernel::boolean::*, modeling::primitives::*};
use rcmg_core::XYZ;

#[test]
fn real_boolean_periodic_wall_has_a_certifiable_parameter_seam() {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(0., 0., 0.),
        XYZ::new(1., 0., 0.),
        XYZ::new(0., 1., 0.),
    )
    .unwrap();
    let target = ExactPrimitiveFactory::cuboid(frame, [2., 2., 1.], Default::default()).unwrap();
    let tool = ExactPrimitiveFactory::cylinder(
        XYZ::new(1., 1., -0.5),
        XYZ::new(0., 0., 1.),
        0.3,
        2.,
        Default::default(),
    )
    .unwrap();
    let result = execute_brep_boolean(
        &target,
        &tool,
        ExactBooleanOperation::Difference,
        Default::default(),
    )
    .unwrap();
    let seams = result.topology.periodic_seam_edges();
    assert_eq!(seams.iter().filter(|&&x| x).count(), 1);
    result.topology.validate().unwrap();
    assert_eq!(result.topology.faces.len(), 7);
    assert_eq!(result.topology.edges.len(), 15);
}
