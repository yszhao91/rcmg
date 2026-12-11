//! 新区间证书的三态和完整片段语义；仅 After，不把旧 API 编译红当 Before。

use rcmg_curve::ParametricCurve;

use rcmg_core::XYZ;
use rcmg_topo::planar_arrangement::PlanarArrangementCurve;

fn line(start: f32, end: f32) -> ParametricCurve {
    ParametricCurve::Line {
        start: XYZ::new(start, 0.0, 0.0),
        end: XYZ::new(end, 0.0, 0.0),
    }
}

#[test]
fn interval_identity_native_reversed_and_split_lines_certify_only_complete_graphs() {
    let first = line(30.0, 34.0);
    let reverse = line(34.0, 30.0);
    let short = line(31.0, 33.0);
    assert!(first.overlaps(&short, 1.0e-4));
    assert_eq!(
        first.coincident_interval(&reverse, (0.0, 1.0), (1.0, 0.0), 1.0e-4),
        Some(true)
    );
    assert_eq!(
        first.coincident_interval(&reverse, (0.0, 0.5), (0.5, 1.0), 1.0e-4),
        Some(true)
    );
    assert_eq!(
        first.coincident_interval(&short, (0.0, 1.0), (0.0, 1.0), 1.0e-4),
        None,
        "存在 overlap 不代表完整片段相同，也不升级为完整Distinct证书"
    );
    assert_eq!(
        first.coincident_interval(&short, (0.25, 0.75), (0.0, 1.0), 1.0e-4),
        None
    );
    let long = line(0.0, 100.0);
    let reversed_long = line(100.0, 0.0);
    // Curve现允许合法微小参数截段；端点舍入仍不能代替完整参数对应证书。
    let tiny = long
        .segment_between(0.0, 2.0e-6)
        .expect("原Curve保留合法小区间");
    assert_eq!(tiny.point_at(1.0), long.point_at(2.0e-6));
    assert_eq!(
        long.coincident_interval(&reversed_long, (0.0, 2.0e-6), (1.0 - 2.0e-6, 1.0), 1.0e-4,),
        None,
        "f32近似补数不升级为精确参数对应"
    );
    let exact_delta = f32::from_bits(0x3600_0000); // 2^-19，补数同样可精确表示。
    let exact_tiny = long
        .segment_between(0.0, exact_delta)
        .expect("精确小区间可截取");
    assert_eq!(exact_tiny.point_at(1.0), long.point_at(exact_delta));
    assert_eq!(
        long.coincident_interval(
            &reversed_long,
            (0.0, exact_delta),
            (1.0 - exact_delta, 1.0),
            1.0e-4
        ),
        Some(true),
    );
    let alias = ParametricCurve::Line {
        start: XYZ::new(f32::from_bits(1_151_755_878), 0.0, 0.0),
        end: XYZ::new(f32::from_bits(1_151_755_887), 0.0, 0.0),
    };
    assert_eq!(alias.point_at(0.375).x.to_bits(), 1_151_755_882);
    assert_eq!(alias.point_at(0.5).x.to_bits(), 1_151_755_882);
    assert_eq!(
        alias.coincident_interval(&alias, (0.0, 0.375), (0.0, 0.5), 1.0e-4),
        None
    );
}

#[test]
fn interval_identity_native_spline_same_representation_and_range_certifies() {
    let curve = ParametricCurve::BSpline {
        degree: 2,
        control_points: vec![
            XYZ::new(30.0, 0.0, 0.0),
            XYZ::new(31.0, 1.0, 0.0),
            XYZ::new(32.0, 0.0, 0.0),
        ],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
        weights: vec![1.0; 3],
        closed: false,
    };
    assert_eq!(
        curve.coincident_interval(&curve.clone(), (0.0, 1.0), (1.0, 0.0), 1.0e-4),
        Some(true)
    );
    assert_eq!(
        curve.coincident_interval(&curve, (0.0, 0.5), (0.5, 1.0), 1.0e-4),
        None,
        "相同来源/表示不证明两个不同 native 区间相同"
    );
    let closing = line(32.0, 30.0);
    assert!(!curve.overlaps(&closing, 1.0e-4));
    assert_eq!(
        curve.coincident_interval(&closing, (0.0, 1.0), (0.0, 1.0), 1.0e-4),
        None,
        "未实现的 overlap false 不升级为 Distinct"
    );
}

#[test]
fn interval_identity_invalid_native_ranges_and_projected_unknown_stay_unknown() {
    let first = line(30.0, 34.0);
    for range in [(0.0, 0.0), (-0.1, 1.0), (0.0, 1.1), (f32::NAN, 1.0)] {
        assert_eq!(
            first.coincident_interval(&first, range, (0.0, 1.0), 1.0e-4),
            None
        );
    }
    let lifted = ParametricCurve::Line {
        start: XYZ::new(30.0, 0.0, 1.0),
        end: XYZ::new(34.0, 0.0, 1.0),
    };
    assert_eq!(
        first.coincident_interval(&lifted, (0.0, 1.0), (0.0, 1.0), 1.0e-4),
        None,
        "原 overlap 是三维规则，不能以 z 差异认证 XY 轨迹不同"
    );
    let reverse = line(34.0, 30.0);
    let minimum = f32::from_bits(1);
    assert_eq!(1.0_f32 - minimum, 1.0);
    assert_eq!(
        first.coincident_interval(&reverse, (0.0, 1.0), (minimum, 1.0), 1.0e-4),
        None
    );
    for tolerance in [f32::NAN, f32::INFINITY, -1.0] {
        assert_eq!(
            first.coincident_interval(&first, (0.0, 1.0), (0.0, 1.0), tolerance),
            None
        );
    }
    let nonfinite_last_knot = ParametricCurve::BSpline {
        degree: 2,
        control_points: vec![
            XYZ::new(30.0, 0.0, 0.0),
            XYZ::new(31.0, 1.0, 0.0),
            XYZ::new(32.0, 0.0, 0.0),
        ],
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, f32::INFINITY],
        weights: vec![1.0; 3],
        closed: false,
    };
    // 原基础校验漏查末尾节点；修回唯一Owner后，非法输入应在结构准入被拒绝。
    assert!(!nonfinite_last_knot.is_valid());
    assert_eq!(
        nonfinite_last_knot.coincident_interval(
            &nonfinite_last_knot,
            (0.0, 1.0),
            (0.0, 1.0),
            1.0e-4
        ),
        None
    );
}
