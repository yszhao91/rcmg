//! 独立 NURBS 几何不变量：齐次权重缩放和合法空间尺度不能制造奇异标架。
use rcmg_core::XYZ;
use rcmg_surface::{
    NurbsSurface,
    intersection::{NurbsIntersectionSurface, Surface},
};

fn plane(size: f32, weight: f32) -> NurbsSurface {
    NurbsSurface::new_with_weights(
        vec![
            vec![XYZ::new(0.0, 0.0, 0.0), XYZ::new(0.0, size, 0.0)],
            vec![XYZ::new(size, 0.0, 0.0), XYZ::new(size, size, 0.0)],
        ],
        vec![vec![weight; 2]; 2],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        1,
    )
}

#[test]
fn uniform_homogeneous_weight_scaling_retains_the_regular_plane() {
    let baseline = plane(1.0, 1.0);
    let scaled = plane(1.0, 2.0_f32.powi(-26));
    let a = NurbsIntersectionSurface::new(&baseline).unwrap();
    let b = NurbsIntersectionSurface::new(&scaled).unwrap();
    for (u, v) in [(0.0, 0.0), (0.25, 0.5), (1.0, 1.0)] {
        let expected = a.differential(u, v).unwrap();
        let actual = b
            .differential(u, v)
            .expect("齐次权重统一缩放不改变几何或秩");
        for (value, reference) in actual.into_iter().zip(expected) {
            assert!((value - reference).length() < 1.0e-6);
        }
        assert!((b.evaluate(u, v) - actual[0]).length() < 1.0e-6);
    }
}

#[test]
fn small_regular_plane_keeps_independent_tangent_directions() {
    let size = 1.0e-4_f32;
    let source = plane(size, 1.0);
    let surface = NurbsIntersectionSurface::new(&source).unwrap();
    let [point, du, dv] = surface
        .differential(0.25, 0.5)
        .expect("正交切向的平面不应按有量纲叉积长度判退化");
    assert!((point / size - XYZ::new(0.25, 0.5, 0.0)).length() < 1.0e-6);
    assert!((du / size - XYZ::new(1.0, 0.0, 0.0)).length() < 1.0e-6);
    assert!((dv / size - XYZ::new(0.0, 1.0, 0.0)).length() < 1.0e-6);
    assert!((surface.normal(0.25, 0.5) - XYZ::new(0.0, 0.0, 1.0)).length() < 1.0e-6);
}
