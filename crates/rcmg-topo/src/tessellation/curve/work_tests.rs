//! 私有检查点定位；不复制曲线求值、排序或细分算法。
use alloc::{vec, vec::Vec};
use rcmg_curve::NurbsCurve;

use super::{
    CurveGeometry, CurveSubdivision, TessellationOptions, TessellationWorkError, XYZ,
    curve_breakpoints, evaluate, sample_curve, sample_curve_with_work, subdivide,
};

#[derive(Debug, PartialEq, Eq)]
struct Stop(usize);

fn near_knots() -> CurveGeometry {
    CurveGeometry::Nurbs(NurbsCurve::new(
        vec![
            XYZ::ZERO,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(1.0, 1.0, 0.0),
            XYZ::new(2.0, 1.0, 0.0),
        ],
        vec![1.0; 4],
        vec![0.0, 0.0, 0.5, 0.5 + f32::EPSILON * 0.5, 1.0, 1.0],
        1,
    ))
}

#[test]
fn knots_keep_filter_eps_merge_and_original_direction() {
    let curve = near_knots();
    for (range, expected) in [
        ((0.0, 1.0), vec![0.0_f32, 0.5, 1.0]),
        ((1.0, 0.0), vec![1.0, 0.5, 0.0]),
        ((-0.25, 1.25), vec![-0.25, 0.0, 0.5, 1.0, 1.25]),
    ] {
        let actual =
            curve_breakpoints(&curve, range.0, range.1, &mut |_| Ok::<_, Stop>(())).unwrap();
        assert_eq!(
            actual.into_iter().map(f32::to_bits).collect::<Vec<_>>(),
            expected.into_iter().map(f32::to_bits).collect::<Vec<_>>()
        );
    }
}

#[test]
fn knot_scan_stops_before_evaluate_and_keeps_original_cause() {
    let mut admitted = 0usize;
    let mut calls = 0;
    let result = curve_breakpoints(&near_knots(), 0.0, 1.0, &mut |amount| {
        calls += 1;
        if admitted == 1 {
            return Err(Stop(admitted));
        }
        admitted = admitted.checked_add(amount).unwrap();
        Ok(())
    });
    assert_eq!(
        result,
        Err(TessellationWorkError::Stopped {
            face_id: None,
            cause: Stop(1)
        })
    );
    assert_eq!((calls, admitted), (2, 1));
}

#[test]
fn recursion_stops_at_first_child_without_output_or_retry() {
    let curve = CurveGeometry::Arc {
        center: XYZ::ZERO,
        radius: 1.0,
        start_angle: 0.0,
        end_angle: core::f32::consts::FRAC_PI_2,
    };
    let (start, end) = (0.0, core::f32::consts::FRAC_PI_2);
    let a = evaluate(&curve, start);
    let b = evaluate(&curve, end);
    let mut output = vec![a];
    let mut calls = 0;
    let mut work = |_| {
        calls += 1;
        assert!(calls <= 3, "停止不得触发右分支或恢复重试");
        if calls == 3 { Err(Stop(2)) } else { Ok(()) }
    };
    let result = subdivide(
        &mut CurveSubdivision {
            curve: &curve,
            options: TessellationOptions {
                chord_tolerance: 1.0e-4,
                max_curve_depth: 8,
            },
            output: &mut output,
            work: &mut work,
        },
        start,
        end,
        a,
        b,
        0,
    );
    assert_eq!(
        result,
        Err(TessellationWorkError::Stopped {
            face_id: None,
            cause: Stop(2)
        })
    );
    assert_eq!(output, vec![a]);
    assert_eq!(calls, 3);
}

#[test]
fn line_two_point_bits_and_parameter_mapping_are_unchanged() {
    let curve = CurveGeometry::Line {
        start: XYZ::new(11742.0, -8110.0, 0.001),
        end: XYZ::new(11742.5, -8109.0, 0.002),
    };
    for range in [(0.0, 1.0), (1.0, 0.0), (-0.25, 1.25), (0.25, 0.25)] {
        let actual =
            sample_curve_with_work(&curve, range, TessellationOptions::default(), &mut |_| {
                Ok::<_, Stop>(())
            })
            .unwrap();
        let old = sample_curve(&curve, range, TessellationOptions::default()).unwrap();
        let bits = |points: Vec<XYZ<f32>>| {
            points
                .into_iter()
                .map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
                .collect::<Vec<_>>()
        };
        assert_eq!(
            bits(actual.clone()),
            bits(vec![evaluate(&curve, range.0), evaluate(&curve, range.1)])
        );
        assert_eq!(bits(actual), bits(old));
    }
}
