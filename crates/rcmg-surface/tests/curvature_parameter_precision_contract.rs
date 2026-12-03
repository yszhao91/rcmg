//! 仅改变参数单位，不能把同一个鞍面误报为平面；公开窄精度结果须显式拒绝丢失。
use rcmg_core::XYZ;
use rcmg_surface::{
    NurbsSurface, NurbsSurfaceDifferentialError, NurbsSurfaceJet, PrincipalDirectionStatus,
    SurfaceAnalysis, evaluate_nurbs_surface_jet, nurbs_differential::evaluate_nurbs_surface_point,
};

fn saddle(width: f32) -> NurbsSurface {
    // x=2u/width-1，y=2v/width-1，z=xy；中心几何始终为主曲率±1。
    NurbsSurface::new(
        vec![
            vec![XYZ::new(-1., -1., 1.), XYZ::new(-1., 1., -1.)],
            vec![XYZ::new(1., -1., -1.), XYZ::new(1., 1., 1.)],
        ],
        vec![0., 0., width, width],
        vec![0., 0., width, width],
        1,
        1,
    )
}

#[test]
fn parameter_units_do_not_erase_signed_curvature_or_fundamental_forms() {
    for width in [1e30, 1e-30] {
        let surface = saddle(width);
        let middle = width * 0.5;
        let curvature = surface.curvature(middle, middle).unwrap();
        assert_eq!(
            curvature.direction_status,
            PrincipalDirectionStatus::Distinct
        );
        assert!((curvature.k1 - 1.).abs() < 2e-5, "{curvature:?}");
        assert!((curvature.k2 + 1.).abs() < 2e-5, "{curvature:?}");
        assert!((curvature.gaussian + 1.).abs() < 2e-5);
        assert!(curvature.mean.abs() < 2e-5);
        let diagonal = core::f32::consts::FRAC_1_SQRT_2;
        for (direction, sign) in [(curvature.direction1, 1.), (curvature.direction2, -1.)] {
            // 特征向量符号不唯一，但正负曲率各自配对(x±y)/sqrt2。
            let alignment = diagonal * (direction.x + sign * direction.y);
            assert!(alignment.abs() > 1. - 2e-5);
            assert!(direction.z.abs() < 2e-5);
        }
        // 独立解析I=(4/w²,0,4/w²)，II=(0,4/w²,0)，保留f64真实量纲。
        let expected = 4. / f64::from(width).powi(2);
        let first = surface.first_fundamental_form(middle, middle).unwrap();
        let second = surface.second_fundamental_form(middle, middle).unwrap();
        for nonzero in [first.0, first.2, second.1] {
            assert!((nonzero / expected - 1.).abs() < 1e-12);
        }
        assert_eq!((first.1, second.0, second.2), (0., 0., 0.));
    }
}

#[test]
fn narrow_jet_explicitly_rejects_nonzero_derivatives_outside_f32_range() {
    for width in [1e30, 1e-30] {
        let surface = saddle(width);
        let middle = width * 0.5;
        assert_eq!(
            evaluate_nurbs_surface_point(&surface, middle, middle).unwrap(),
            XYZ::ZERO
        );
        // 法向本身可表示时，不应因无关二阶导数窄化失败而返回NaN。
        assert_eq!(surface.normal(middle, middle), XYZ::Z);
        // 分别覆盖duv非零下溢与上溢；合法位置不能掩盖无法表示的微分结果。
        assert_eq!(
            evaluate_nurbs_surface_jet(&surface, middle, middle),
            Err(NurbsSurfaceDifferentialError::NonFiniteData)
        );
    }
}

#[test]
fn default_jet_type_preserves_representable_derivatives_and_zero_components() {
    let jet: NurbsSurfaceJet = evaluate_nurbs_surface_jet(&saddle(1.), 0.5, 0.5).unwrap();
    assert_eq!(jet.point, XYZ::ZERO);
    assert_eq!(jet.derivative_u, XYZ::new(2., 0., 0.));
    assert_eq!(jet.derivative_v, XYZ::new(0., 2., 0.));
    assert_eq!(jet.derivative_uv, XYZ::new(0., 0., 4.));
    assert_eq!(jet.derivative_uu, XYZ::ZERO);
    assert_eq!(jet.derivative_vv, XYZ::ZERO);
    assert_eq!(jet.normal, XYZ::Z);
}
