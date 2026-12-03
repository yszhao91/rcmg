//! 真实双线性NURBS面片的交线，防止空追踪占位被当作正常无交。
use rcmg_core::XYZ;
use rcmg_surface::{intersect_surfaces, nurbs::NurbsSurface};

#[test]
fn crossing_bilinear_patches_produce_the_analytic_segment() {
    let xy = NurbsSurface::new(
        vec![
            vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, 1.0, 0.0)],
            vec![XYZ::new(1.0, 0.0, 0.0), XYZ::new(1.0, 1.0, 0.0)],
        ],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        1,
    );
    let vertical = NurbsSurface::new(
        vec![
            vec![XYZ::new(0.37, 0.0, -1.0), XYZ::new(0.37, 0.0, 1.0)],
            vec![XYZ::new(0.37, 1.0, -1.0), XYZ::new(0.37, 1.0, 1.0)],
        ],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        1,
    );
    let curves = intersect_surfaces(&xy, &vertical, 1e-5);
    assert!(!curves.is_empty(), "双线性面片的横截交线不能恒为空");
    for curve in curves {
        assert!(curve.len() >= 2);
        for point in curve {
            assert!((point.x - 0.37).abs() < 1e-5);
            assert!(point.z.abs() < 1e-5);
            assert!(point.y >= -1e-5 && point.y <= 1.0 + 1e-5);
        }
    }
}
