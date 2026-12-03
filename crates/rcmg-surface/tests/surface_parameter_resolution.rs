//! 独立原生参数精度回归：域内差分不得把合法平面变成 NaN。
use rcmg_core::XYZ;
use rcmg_surface::intersection::{
    FunctionSurface, Surface, SurfaceIntersectionSeed, SurfaceTraceTermination,
    trace_surface_branch,
};

#[test]
fn finite_difference_retains_f64_native_parameter_resolution() {
    let base = 1.0e16_f64;
    let plane = FunctionSurface::new(
        |u, v| XYZ::new(u - base, v, 0.0),
        (base, base + 8.0, -1.0, 1.0),
    )
    .unwrap();
    for u in [base, base + 4.0, base + 8.0] {
        let derivative = plane.derivative_u(u, 0.0);
        assert_eq!(derivative, XYZ::new(1.0, 0.0, 0.0), "u={u}");
    }
}

#[test]
fn finite_difference_retains_f32_native_parameter_resolution() {
    let base = 1.0e8_f32;
    let plane = FunctionSurface::new(
        |u, v| XYZ::new(u - base, v, 0.0),
        (base, base + 32.0, -1.0, 1.0),
    )
    .unwrap();
    for u in [base, base + 16.0, base + 32.0] {
        assert_eq!(plane.derivative_u(u, 0.0), XYZ::new(1.0, 0.0, 0.0));
    }
}

#[test]
fn shifted_native_plane_traces_the_same_geometric_segment() {
    let base = 1.0e16_f64;
    let plane = FunctionSurface::new(
        |u, v| XYZ::new(u - base, v, 0.0),
        (base, base + 8.0, -1.0, 1.0),
    )
    .unwrap();
    let cross = FunctionSurface::new(|u, v| XYZ::new(4.0, u, v), (-1.0, 1.0, -1.0, 1.0)).unwrap();
    let branch = trace_surface_branch(
        &plane,
        &cross,
        SurfaceIntersectionSeed {
            surface1: (base + 4.0, 0.0),
            surface2: (0.0, 0.0),
        },
        1.0e-10,
        0.25,
        16,
    )
    .expect("合法的移位参数平面必须保留规则横截交线");
    assert_eq!(branch.start, SurfaceTraceTermination::ParameterBoundary);
    assert_eq!(branch.end, SurfaceTraceTermination::ParameterBoundary);
    let data = branch.intersection;
    let first = data.points.first().unwrap().y;
    let last = data.points.last().unwrap().y;
    assert!((first.min(last) + 1.0).abs() < 1.0e-10);
    assert!((first.max(last) - 1.0).abs() < 1.0e-10);
    for ((point, uv), other) in data.points.iter().zip(&data.params1).zip(&data.params2) {
        assert!((point.x - 4.0).abs() < 1.0e-10 && point.z.abs() < 1.0e-10);
        assert!((plane.evaluate(uv.0, uv.1) - *point).length() < 1.0e-10);
        assert!((cross.evaluate(other.0, other.1) - *point).length() < 1.0e-10);
    }
    assert!(
        data.points
            .windows(2)
            .all(|p| (p[1].y - p[0].y) * (last - first) > 0.0)
    );
}
