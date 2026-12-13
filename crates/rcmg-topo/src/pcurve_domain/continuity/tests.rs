//! 参数框的等距假设会错误拒绝合法接点；空间预算不能变成更宽的二维边界带。
use super::*;
use alloc::vec;

fn domain(gap: f32, at_closure: bool) -> ExactParameterFaceDomain {
    let mut segments = Vec::new();
    let p = [[0., 0.], [1., 0.], [1., 1.], [0., 1.]];
    for i in 0..4 {
        let mut a = p[i];
        let mut b = p[(i + 1) % 4];
        if at_closure && i == 3 {
            b[1] = gap;
        }
        if !at_closure && i == 1 {
            a[1] = gap;
        }
        segments.push(OrientedPCurveSegment {
            curve: ParametricCurve2D::Line {
                origin: a,
                direction: [b[0] - a[0], b[1] - a[1]],
            },
            parameter_range: (0., 1.),
            reversed: false,
        });
    }
    ExactParameterFaceDomain {
        outer: ExactParameterLoop { segments },
        holes: vec![],
    }
}
#[test]
fn spatial_continuity_is_anisotropic_without_expanding_classification_band() {
    let gap = f32::from_bits(889978880);
    let options = PCurveDomainOptions {
        tolerance: 1e-8,
        max_depth: 8,
    };
    let budget = PCurveContinuityBudget {
        parameter_speeds: [3.4, 1.9],
        // 闭合段的f32减法再加法使末点比字面gap多一次舍入；按实际原生求值检验。
        geometric_tolerance: 1.1e-6,
    };
    let large_v = PCurveContinuityBudget {
        parameter_speeds: [1.9, 3.4],
        ..budget
    };
    for closure in [false, true] {
        let source = domain(gap, closure);
        let copy = source.clone();
        assert!(source.tessellate(options).is_err());
        let view = source
            .tessellate_periodic_with_continuity(options, 0., budget)
            .unwrap();
        assert_eq!(view.classify([0.5, 0.5]), ParameterFaceLocation::Inside);
        assert_eq!(
            view.classify([1. + 1e-6, 0.5]),
            ParameterFaceLocation::Outside
        );
        assert!(
            source
                .tessellate_periodic_with_continuity(options, 0., large_v)
                .is_err()
        );
        assert_eq!(source, copy);
    }
    assert!(budget.certifies_gap([0., 0.], [0., gap]));
    assert!(!budget.certifies_gap([0., 0.], [gap, 0.]));
}
#[test]
fn invalid_spatial_budgets_are_rejected_before_tessellation() {
    let source = domain(0., false);
    for speed in [f64::NAN, f64::INFINITY, 0., -1.] {
        let budget = PCurveContinuityBudget {
            parameter_speeds: [speed, 1.],
            geometric_tolerance: 1e-6,
        };
        assert!(
            source
                .tessellate_periodic_with_continuity(PCurveDomainOptions::default(), 0., budget)
                .is_err()
        );
    }
}

#[test]
fn empty_public_parameter_loops_reject_without_panicking() {
    let empty = ExactParameterLoop { segments: vec![] };
    let options = PCurveDomainOptions::default();
    assert!(empty.tessellate(options).is_err());
    let budget = PCurveContinuityBudget {
        parameter_speeds: [1., 1.],
        geometric_tolerance: 1e-6,
    };
    for source in [
        ExactParameterFaceDomain {
            outer: empty.clone(),
            holes: vec![],
        },
        ExactParameterFaceDomain {
            outer: domain(0., false).outer,
            holes: vec![empty.clone()],
        },
    ] {
        assert!(source.tessellate(options).is_err());
        assert!(source.tessellate_periodic(options, 6.).is_err());
        assert!(
            source
                .tessellate_periodic_with_continuity(options, 6., budget)
                .is_err()
        );
    }
}
