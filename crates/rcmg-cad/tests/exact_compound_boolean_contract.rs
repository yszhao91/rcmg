//! 多实体解析曲面操作数的集合布尔契约。

use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, ExactBrepBooleanStrategy,
    execute_brep_boolean,
};
use rcmg_cad::append_brep;
use rcmg_cad::exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveOptions};
use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

fn cylinder(origin_z: f32, radius: f32, height: f32) -> BRepTopology {
    ExactPrimitiveFactory::cylinder(
        XYZ::new(0.0, 0.0, origin_z),
        XYZ::new(0.0, 0.0, 1.0),
        radius,
        height,
        ExactPrimitiveOptions::default(),
    )
    .unwrap()
}

#[test]
fn curved_shaft_unions_with_multi_solid_analytic_collars() {
    let shaft = cylinder(0.0, 5.0, 30.0);
    let mut collars = BRepTopology::new();
    append_brep(&mut collars, &cylinder(7.0, 8.0, 6.0));
    append_brep(&mut collars, &cylinder(18.0, 7.0, 6.0));
    assert_eq!(collars.solids.len(), 2);

    let result = execute_brep_boolean(
        &shaft,
        &collars,
        ExactBooleanOperation::Union,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();
    assert_eq!(result.strategy, ExactBrepBooleanStrategy::Analytic);
    assert_eq!(result.topology.solids.len(), 1);
    assert_eq!(result.face_sources.len(), result.topology.faces.len());
    assert!(
        result
            .face_sources
            .iter()
            .all(|sources| !sources.is_empty())
    );
    result.topology.validate().unwrap();
}
