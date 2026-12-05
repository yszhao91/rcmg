//! 产品齿形链的独立Owner回归；全部长度为m，保留原大尺度压力输入。
use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, execute_brep_boolean,
};
use rcmg_cad::api::modeling::gearing::SpurGearSpecification;
use rcmg_cad::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, ExactRigidTransform, append_brep,
    extrude_exact_regions, try_transform_brep_rigid,
};
use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, ExactBRepValidationOptions, validate_exact_brep};

const TOLERANCE: f32 = 1e-5;

#[test]
fn twenty_tooth_specification_unites_two_local_teeth_with_native_curve_boundaries() {
    assert_partial_gear(20, 2);
}

#[test]
fn sixty_tooth_specification_unites_two_local_teeth_without_more_search_budget() {
    assert_partial_gear(60, 2);
}

#[test]
fn growing_six_tooth_union_keeps_closed_manifold_and_analytic_curves() {
    assert_partial_gear(20, 6);
}

fn assert_partial_gear(teeth: u32, count: u32) -> BRepTopology {
    let specification = SpurGearSpecification {
        module: 1.5_f32,
        tooth_count: teeth,
        pressure_angle: 20.0_f32.to_radians(),
        profile_shift: 0.0,
        addendum_coefficient: 1.0,
        clearance_coefficient: 0.25,
    };
    let radius = specification.dimensions().unwrap().root_radius;
    let root = XYZ::new(radius, 0.0, 0.0);
    let mut circle = Vec::new();
    let support = arc(root, root, core::f32::consts::TAU).curve;
    for i in 0..4 {
        let range = (
            i as f32 * core::f32::consts::FRAC_PI_2,
            (i + 1) as f32 * core::f32::consts::FRAC_PI_2,
        );
        circle.push(ExactProfileEdge {
            source_name: format!("root-{i}"),
            start: rcmg_topo::evaluate_curve(&support, range.0),
            end: if i == 3 {
                root
            } else {
                rcmg_topo::evaluate_curve(&support, range.1)
            },
            curve: support.clone(),
            parameter_range: range,
        });
    }
    let blank = extrude(circle);
    let tooth = extrude(prepare_tooth(tooth_edges(specification, radius)));
    let mut pattern = BRepTopology::new();
    let total = (360.0 * (count - 1) as f32 / teeth as f32).to_radians();
    for i in 0..count {
        // 与宿主相同：原f32总角度，f64计算四元数后存回f32，不改输入尺度。
        let half = f64::from(total) * f64::from(i) / f64::from(count - 1) * 0.5;
        let transform =
            ExactRigidTransform::new(XYZ::ZERO, [0.0, 0.0, half.sin() as f32, half.cos() as f32])
                .unwrap();
        append_brep(
            &mut pattern,
            &try_transform_brep_rigid(&tooth, transform, 1e-6).unwrap(),
        );
    }
    let result = execute_brep_boolean(
        &blank,
        &pattern,
        ExactBooleanOperation::Union,
        ExactAnalyticBooleanPipelineOptions {
            geometric_tolerance: TOLERANCE,
            probe_distance: 0.001,
            ..ExactAnalyticBooleanPipelineOptions::default()
        },
    )
    .unwrap_or_else(|error| panic!("teeth={teeth}, count={count}: {error:?}"));
    let topology = result.topology;
    assert_eq!(topology.solids.len(), 1);
    let report = validate_exact_brep(
        &topology,
        ExactBRepValidationOptions {
            parameter_tolerance: TOLERANCE,
            reject_orphans: true,
            ..ExactBRepValidationOptions::default()
        },
    );
    assert!(report.is_valid(), "{report:#?}");
    assert!(
        report
            .shells
            .iter()
            .all(|s| s.closed && s.manifold && s.orientable)
    );
    assert!(
        topology
            .edges
            .iter()
            .any(|e| matches!(e.curve, CurveGeometry::Nurbs(_)))
    );
    assert!(
        topology
            .edges
            .iter()
            .any(|e| matches!(e.curve, CurveGeometry::CircularArc { .. }))
    );
    topology
}

#[test]
fn sixty_tooth_body_can_be_bored_with_retained_point_boundaries() {
    let topology = assert_partial_gear(60, 2);
    // 与真实无放置面ThroughAll路径相同：厚12m、直径12m、两端原margin。
    let diameter = 12.0;
    let margin = 12.0 * 0.05 + diameter;
    let cutter = rcmg_cad::build_exact_hole_cutter(
        &rcmg_cad::HoleCutterParams {
            origin: XYZ::new(0., 0., -margin),
            direction: XYZ::new(0., 0., 1.),
            diameter,
            depth: 12.0 + margin * 2.0,
            tip_angle_degrees: 118.,
            segments: 12,
            kind: rcmg_cad::HoleCutterKind::Simple,
            flat_end: true,
        },
        1e-6,
    )
    .unwrap();
    let result = rcmg_cad::execute_single_solid_boolean_sequence(
        &topology,
        0,
        &cutter.bodies,
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .unwrap();
    assert_eq!(result.topology.solids.len(), 1);
    let report = validate_exact_brep(
        &result.topology,
        ExactBRepValidationOptions {
            parameter_tolerance: TOLERANCE,
            reject_orphans: true,
            ..Default::default()
        },
    );
    assert!(report.is_valid(), "{report:#?}");
    assert!(
        report
            .shells
            .iter()
            .all(|s| s.closed && s.manifold && s.orientable)
    );
}

#[path = "support/gear_boolean_precision.rs"]
mod support;
use support::{arc, extrude, prepare_tooth, tooth_edges};
