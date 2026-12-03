//! 真实CAD母线投影消费的解析两根与缺证书错误链。
use super::intersect;
use crate::{ExactFacePairIntersectionError, ExactFacePairRelation, ExactIntersectionCurve3};
use rcmg_core::XYZ;
use rcmg_curve::{NurbsCurve, UnresolvedReason};
use rcmg_topo::{CurveGeometry, SurfaceGeometry};

fn extrusion(curve: NurbsCurve<f32>) -> SurfaceGeometry {
    SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Nurbs(curve),
        direction: XYZ::Z,
    }
}
#[test]
fn projected_profile_reports_both_crossings_instead_of_disjoint() {
    let first = extrusion(NurbsCurve::new(
        vec![XYZ::ZERO, XYZ::new(0.5, 2., 0.), XYZ::X],
        vec![1.; 3],
        vec![2., 2., 2., 6., 6., 6.],
        2,
    ));
    let height = 255. / 256.;
    let second = extrusion(NurbsCurve::new(
        vec![XYZ::new(0., height, 0.), XYZ::new(1., height, 0.)],
        vec![1.; 2],
        vec![-3., -3., 5., 5.],
        1,
    ));
    let report = intersect(&first, &second, 1e-5).unwrap().unwrap();
    assert_eq!(report.relation, ExactFacePairRelation::Transverse);
    assert_eq!(report.curves.len(), 2);
    let mut origins: Vec<_> = report
        .curves
        .iter()
        .map(|curve| match curve {
            ExactIntersectionCurve3::Line(line) => line.origin,
            _ => panic!("拉伸交线必须保留母线方向"),
        })
        .collect();
    origins.sort_by(|a, b| a.x.total_cmp(&b.x));
    for (origin, x) in origins.into_iter().zip([15. / 32., 17. / 32.]) {
        assert!((origin.x - x).abs() < 5e-5, "{origin:?}");
        assert!((origin.y - height).abs() < 1e-5, "{origin:?}");
    }
}

#[test]
fn valid_profile_exceeding_interval_budget_is_not_classified_disjoint() {
    // 64次作者仍合法；区间证书预算为63次，只能报告未解决，不能伪造空交线。
    let first = extrusion(NurbsCurve::new(
        (0..65).map(|i| XYZ::new(i as f32 / 64., 0., 0.)).collect(),
        vec![1.; 65],
        [vec![0.; 65], vec![1.; 65]].concat(),
        64,
    ));
    let second = extrusion(NurbsCurve::new(
        vec![XYZ::new(0., 1., 0.), XYZ::new(1., 1., 0.)],
        vec![1.; 2],
        vec![0., 0., 1., 1.],
        1,
    ));
    assert!(matches!(
        intersect(&first, &second, 1e-5),
        Err(ExactFacePairIntersectionError::CurveSearchIncomplete {
            reason: UnresolvedReason::MissingConservativeBounds,
            ..
        })
    ));
}
