//! 独立发布合同：解析微分与单点求值的舍入差异不能绕过原曲面残差。
use rcmg_core::XYZ;
use rcmg_surface::{
    NurbsSurface,
    intersection::{
        FunctionSurface, NurbsIntersectionSurface, Surface, SurfaceIntersectionSeed,
        trace_surface_branch,
    },
};

#[test]
fn published_nurbs_point_must_satisfy_both_original_evaluators() {
    let source = NurbsSurface::new_with_weights(
        vec![
            vec![XYZ::new(0.1, 0.2, 0.1), XYZ::new(0.1, 2.7, 0.1)],
            vec![XYZ::new(1.3, 0.2, 0.1), XYZ::new(1.3, 2.7, 0.1)],
        ],
        vec![vec![1.1, 2.3], vec![4.7, 7.9]],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        1,
        1,
    );
    let a = NurbsIntersectionSurface::new(&source).unwrap();
    let jet_point = a.differential(0.25, 0.5).unwrap()[0];
    let b = FunctionSurface::new(|u, v| XYZ::new(u, jet_point.y, v), (0.0, 2.0, 0.0, 1.0)).unwrap();
    let tolerance = 1.0e-8_f32;
    let result = trace_surface_branch(
        &a,
        &b,
        SurfaceIntersectionSeed {
            surface1: (0.25, 0.5),
            surface2: (jet_point.x, jet_point.z),
        },
        tolerance,
        0.1,
        1,
    );
    // 低于当前f32求值分辨率时可以明确拒绝；成功则每一个发布点都必须达标。
    if let Ok(branch) = result {
        let data = branch.intersection;
        assert!(!data.points.is_empty());
        for ((point, uv), other) in data.points.iter().zip(&data.params1).zip(&data.params2) {
            let left = a.evaluate(uv.0, uv.1);
            let right = b.evaluate(other.0, other.1);
            assert!((left - *point).length() <= tolerance);
            assert!(
                (right - *point).length() <= tolerance,
                "发布点={point:?}, 原曲面2={right:?}, 容差={tolerance}"
            );
            assert!((left - right).length() <= tolerance);
        }
    }
}
