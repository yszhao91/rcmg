//! Linux原生反向角度框与伪造微小相位的独立回归。
use super::*;
fn reversed_native_frame(phase: f32) -> (BRepTopology, Vec<EdgeId>) {
    let (mut t, seams) = walls_at(1, phase);
    let range = (-phase, -phase + core::f32::consts::TAU);
    for (edge_index, row_index) in [(1, 0), (2, 2)] {
        let edge = &mut t.edges[edge_index];
        edge.parameter_range = range;
        if let CurveGeometry::CircularArc {
            normal,
            start_angle,
            end_angle,
            ..
        } = &mut edge.curve
        {
            *normal = XYZ::new(0., 0., -1.);
            *start_angle = range.0;
            *end_angle = range.1;
        }
        let row = &mut t.pcurves[row_index];
        row.parameter_range = range;
        if let ParametricCurve2D::Line { origin, direction } = &mut row.curve {
            origin[0] = core::f32::consts::TAU;
            direction[0] = -1.;
        }
        let occurrence = &mut t.loops[0].edges[row_index];
        occurrence.orientation = if occurrence.orientation == EdgeOrientation::Forward {
            EdgeOrientation::Reversed
        } else {
            EdgeOrientation::Forward
        };
    }
    t.validate().unwrap();
    (t, seams)
}

#[test]
fn linux_boolean_reversed_phase_uses_one_exact_angle_expression_not_rounded_period_subtraction() {
    for phase in [core::f32::consts::FRAC_PI_2, 0.3, 1e-8, f32::from_bits(1)] {
        let (t, seams) = reversed_native_frame(phase);
        assert!(t.periodic_seam_edges()[seams[0].0], "phase={phase}");
    }
    // 从CI原件提取：RN(TAU-(-PI/2))-TAU会丢掉一次舍入，不能作为原相位证据。
    let hi = core::f32::consts::FRAC_PI_2 + core::f32::consts::TAU;
    assert_ne!(hi - core::f32::consts::TAU, core::f32::consts::FRAC_PI_2);
}

#[test]
fn reversed_circle_does_not_certify_a_forged_minimum_subnormal_phase() {
    let (mut t, seams) = reversed_native_frame(0.);
    assert!(t.periodic_seam_edges()[seams[0].0]);
    if let ParametricCurve2D::Line { origin, .. } = &mut t.pcurves[3].curve {
        origin[0] = f32::from_bits(1);
    }
    assert!(!t.periodic_seam_edges()[seams[0].0]);
}
