//! 曲率方向和质量半径的解析正控；不使用被测微分/谱核计算期望值。
use rcmg_core::XYZ;
use rcmg_surface::{
    NurbsSurface, PrincipalDirectionStatus, SurfaceAnalysis, SurfaceCurvature,
    evaluate_surface_quality,
};

fn saddle() -> NurbsSurface {
    // x=2u-1，y=2v-1，z=xy；中心法向+Z，主曲率±1。
    NurbsSurface::new(
        vec![
            vec![XYZ::new(-1., -1., 1.), XYZ::new(-1., 1., -1.)],
            vec![XYZ::new(1., -1., -1.), XYZ::new(1., 1., 1.)],
        ],
        vec![0., 0., 1., 1.],
        vec![0., 0., 1., 1.],
        1,
        1,
    )
}

fn quadratic_patch(point: impl Fn(usize, usize) -> XYZ<f32>) -> NurbsSurface {
    NurbsSurface::new(
        (0..3)
            .map(|i| (0..3).map(|j| point(i, j)).collect())
            .collect(),
        vec![0., 0., 0., 1., 1., 1.],
        vec![0., 0., 0., 1., 1., 1.],
        2,
        2,
    )
}

fn paraboloid(a: f32, b: f32) -> NurbsSurface {
    let linear = [-1., 0., 1.];
    let square = [1., -1., 1.];
    // 独立Bernstein控制系数表示z=(a*x²+b*y²)/2，中心k分别为a和b。
    quadratic_patch(|i, j| XYZ::new(linear[i], linear[j], 0.5 * (a * square[i] + b * square[j])))
}

fn dot(a: XYZ<f32>, b: XYZ<f32>) -> f64 {
    f64::from(a.x) * f64::from(b.x)
        + f64::from(a.y) * f64::from(b.y)
        + f64::from(a.z) * f64::from(b.z)
}

fn assert_frame(curvature: &SurfaceCurvature, normal: XYZ<f32>) {
    for direction in [curvature.direction1, curvature.direction2] {
        assert!(
            [direction.x, direction.y, direction.z]
                .into_iter()
                .all(f32::is_finite)
        );
        assert!(
            (dot(direction, direction) - 1.).abs() < 2e-5,
            "非单位主方向：{direction:?}"
        );
        assert!(
            dot(direction, normal).abs() < 2e-5,
            "主方向不在切平面：{direction:?}"
        );
    }
    assert!(dot(curvature.direction1, curvature.direction2).abs() < 2e-5);
}

fn assert_pair(value: f32, direction: XYZ<f32>, expected_value: f32, expected_direction: XYZ<f32>) {
    assert!(
        (value / expected_value - 1.).abs() < 2e-4,
        "主曲率错误：actual={value}, expected={expected_value}"
    );
    // 特征向量正负任意，但它必须与对应有符号特征值配对。
    assert!(
        dot(direction, expected_direction).abs() > 1. - 2e-5,
        "主方向与曲率不匹配：actual={direction:?}, expected=±{expected_direction:?}"
    );
}

fn diagonal(sign: f32) -> XYZ<f32> {
    let h = core::f32::consts::FRAC_1_SQRT_2;
    XYZ::new(h, sign * h, 0.)
}

fn assert_saddle(curvature: &SurfaceCurvature) {
    assert_eq!(
        curvature.direction_status,
        PrincipalDirectionStatus::Distinct
    );
    assert_frame(curvature, XYZ::Z);
    assert_pair(curvature.k1, curvature.direction1, 1., diagonal(1.));
    assert_pair(curvature.k2, curvature.direction2, -1., diagonal(-1.));
    assert!((curvature.gaussian + 1.).abs() < 3e-4);
    assert!(curvature.mean.abs() < 2e-4);
}

#[test]
fn bilinear_saddle_principal_directions_are_paired_diagonals() {
    assert_saddle(&saddle().curvature(0.5, 0.5).unwrap());
}

#[test]
fn nonorthogonal_parameter_metric_does_not_change_geometric_directions() {
    let linear = [-1., 0., 1.];
    let square = [1., -1., 1.];
    // x=s+t，y=t，z=s*t+t²仍是z=xy；中心I=[[4,4],[4,8]]，II=[[0,4],[4,8]]。
    // I^-1*II=[[-1,0],[1,1]]不对称，不能直接当作对称矩阵求谱。
    let surface = quadratic_patch(|i, j| {
        XYZ::new(
            linear[i] + linear[j],
            linear[j],
            linear[i] * linear[j] + square[j],
        )
    });
    assert_eq!(
        surface.first_fundamental_form(0.5, 0.5).unwrap(),
        (4., 4., 8.)
    );
    assert_eq!(
        surface.second_fundamental_form(0.5, 0.5).unwrap(),
        (0., 4., 8.)
    );
    assert_saddle(&surface.curvature(0.5, 0.5).unwrap());
}

#[test]
fn elliptic_surface_keeps_each_direction_paired_with_its_curvature() {
    let curvature = paraboloid(1., 2.).curvature(0.5, 0.5).unwrap();
    assert_frame(&curvature, XYZ::Z);
    assert_pair(curvature.k1, curvature.direction1, 2., XYZ::Y);
    assert_pair(curvature.k2, curvature.direction2, 1., XYZ::X);
}

#[test]
fn rigid_transform_and_uniform_scale_preserve_principal_geometry() {
    for exponent in [-12, 0, 12] {
        let scale = 2_f32.powi(exponent);
        // 循环坐标轴置换是行列式+1的旋转，避免反射改变法向约定。
        let rotate = |p: XYZ<f32>| XYZ::new(p.z, p.x, p.y);
        let mut surface = saddle();
        for row in &mut surface.control_points {
            for point in row {
                *point = (rotate(*point) + XYZ::new(8., -4., 2.)) * scale;
            }
        }
        let curvature = surface.curvature(0.5, 0.5).unwrap();
        assert_frame(&curvature, XYZ::X);
        assert_pair(
            curvature.k1,
            curvature.direction1,
            1. / scale,
            rotate(diagonal(1.)),
        );
        assert_pair(
            curvature.k2,
            curvature.direction2,
            -1. / scale,
            rotate(diagonal(-1.)),
        );
        assert!((curvature.gaussian * scale * scale + 1.).abs() < 3e-4);
        assert!((curvature.mean * scale).abs() < 2e-4);
    }
}

#[test]
fn umbilic_has_valid_curvature_and_an_arbitrary_orthonormal_tangent_basis() {
    let curvature = paraboloid(2., 2.).curvature(0.5, 0.5).unwrap();
    assert_eq!(
        curvature.direction_status,
        PrincipalDirectionStatus::Indeterminate
    );
    assert_frame(&curvature, XYZ::Z);
    assert!((curvature.k1 - 2.).abs() < 4e-4);
    assert!((curvature.k2 - 2.).abs() < 4e-4);
    assert!((curvature.gaussian - 4.).abs() < 1e-3);
    // 脐点所有切向都是主方向；不能把某一固定X/Y朝向写成唯一正确答案。
}

#[test]
fn planar_patch_is_a_zero_curvature_nonunique_direction_positive_control() {
    let surface = quadratic_patch(|i, j| {
        let u = i as f32 - 1.;
        let v = j as f32 - 1.;
        XYZ::new(u + v, 2. * v, 0.)
    });
    let curvature = surface.curvature(0.5, 0.5).unwrap();
    assert_eq!(
        curvature.direction_status,
        PrincipalDirectionStatus::Indeterminate
    );
    assert_frame(&curvature, XYZ::Z);
    assert_eq!(curvature.k1, 0.);
    assert_eq!(curvature.k2, 0.);
    assert_eq!(curvature.gaussian, 0.);
    assert_eq!(curvature.mean, 0.);
}

#[test]
fn saddle_quality_cannot_discard_finite_principal_radii_when_mean_is_zero() {
    let quality = evaluate_surface_quality(&saddle(), 3).unwrap();
    // 3×3物理网格x,y∈{-1,0,1}：中心半径1，轴点2，角点sqrt3及3sqrt3。
    // 最小半径严格为1；1/|平均曲率|会忽略中心并错误给出角点的3sqrt3。
    assert!(
        (quality.min_radius - 1.).abs() < 2e-4,
        "鞍面主曲率±1不能被零平均曲率隐藏：{quality:?}"
    );
    // 每点取两个方向中更紧的半径后，9点依次为1、四个2、四个sqrt3。
    assert!((quality.max_radius - 2.).abs() < 2e-4);
    assert!((quality.avg_radius - (1. + 4. * 3_f32.sqrt() / 9.)).abs() < 2e-4);
    assert_eq!(quality.sample_count, 9);
    assert_eq!(quality.flat_sample_count, 0);
}
