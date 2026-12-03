//! 整数/二次幂面积独立oracle；不使用三角化或待测面积作为期望。
use super::*;
use alloc::vec;

#[test]
fn exact_f32_polygon_area_preserves_large_translation_and_both_directions() {
    for offset in [0., 1048576., -1048576., 16777216.] {
        let ring = [
            [offset, offset],
            [offset + 4., offset],
            [offset + 4., offset + 2.],
            [offset, offset + 2.],
        ];
        let area = signed_area_expansion(&ring).unwrap();
        assert_eq!(area.sign(), 1);
        assert_eq!(area.estimate(), 8.);
        assert_eq!(signed_area(&ring), 8.);
        let reverse = ring.into_iter().rev().collect::<alloc::vec::Vec<_>>();
        assert_eq!(signed_area_expansion(&reverse).unwrap().sign(), -1);
        assert_eq!(signed_area_expansion(&reverse).unwrap().estimate(), -8.);
    }
}
#[test]
fn expansion_area_covers_f32_underflow_and_overflow_without_changing_legacy_estimate_type() {
    for exponent in [-100, -70, 0, 70, 100] {
        let side = f32::from_bits(((exponent + 127) as u32) << 23);
        let ring = [[0., 0.], [side, 0.], [side, side], [0., side]];
        let area = signed_area_expansion(&ring).unwrap();
        assert_eq!(area.sign(), 1);
        let expected = f64::from_bits(((2 * exponent + 1023) as u64) << 52);
        assert_eq!(area.estimate(), expected);
        assert_eq!(signed_area(&ring), expected as f32);
    }
    assert_eq!(signed_area_expansion(&[]).unwrap().sign(), 0);
    assert!(signed_area_expansion(&[[0., 0.], [f32::NAN, 1.]]).is_err());
}
#[test]
fn exact_loop_public_witness_keeps_original_budget_errors_and_large_uv_role_comparison() {
    use crate::{
        ExactParameterLoop, OrientedPCurveSegment, PCurveDomainOptions, ParametricCurve2D,
    };
    let offset = 1048576.;
    let ring = |side: f32| {
        let corners = [
            [offset, offset],
            [offset + side, offset],
            [offset + side, offset + side],
            [offset, offset + side],
        ];
        ExactParameterLoop {
            segments: (0..4)
                .map(|i| OrientedPCurveSegment {
                    curve: ParametricCurve2D::Line {
                        origin: corners[i],
                        direction: [
                            corners[(i + 1) % 4][0] - corners[i][0],
                            corners[(i + 1) % 4][1] - corners[i][1],
                        ],
                    },
                    parameter_range: (0., 1.),
                    reversed: false,
                })
                .collect(),
        }
    };
    let outer = ring(4.);
    let hole = ring(2.);
    let options = PCurveDomainOptions::default();
    assert_eq!(
        outer.signed_area_expansion(options).unwrap().estimate(),
        16.
    );
    assert_eq!(
        super::super::boundary_roles::connected_parameter_outer_boundary(
            &outer,
            &[hole, outer.clone()],
            options
        )
        .unwrap(),
        1
    );
    assert_eq!(
        outer.signed_area_expansion(PCurveDomainOptions {
            tolerance: 0.,
            ..options
        }),
        Err(super::super::PCurveDomainError::InvalidTolerance)
    );
    assert_eq!(
        outer.signed_area_expansion(PCurveDomainOptions {
            max_depth: 0,
            ..options
        }),
        Err(super::super::PCurveDomainError::InvalidDepth)
    );
    assert_eq!(
        ExactParameterLoop { segments: vec![] }.signed_area_expansion(options),
        Err(super::super::PCurveDomainError::InvalidTopology)
    );
}
