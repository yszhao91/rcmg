//! 紧角容差及几何量的原生f64合同；长度m，面积m²，体积m³。
use rcmg_core::{Vec3, XY};
use rcmg_geometry::{Axis2, Cylinder, Direction2, Direction3, Point3, Sphere};

#[test]
fn exact_parallel_and_orthogonal_directions_accept_tight_radian_tolerance() {
    let tolerance_rad = 1.0e-12_f64;
    let horizontal = Direction2::new(1.0_f64, 0.0);
    assert!(horizontal.is_parallel(&Direction2::new(-1.0, 0.0), tolerance_rad));
    assert!(horizontal.is_perpendicular(&Direction2::new(0.0, 1.0), tolerance_rad));
    let axis = Axis2::new(XY::ZERO, XY::new(1.0_f64, 0.0));
    assert!(axis.is_parallel(&Axis2::new(XY::ZERO, XY::new(-1.0, 0.0)), tolerance_rad));
    assert!(axis.is_perpendicular(&Axis2::new(XY::ZERO, XY::new(0.0, 1.0)), tolerance_rad));
    let spatial = Direction3::new(1.0_f64, 0.0, 0.0);
    assert!(spatial.is_parallel(&Direction3::new(-1.0, 0.0, 0.0), tolerance_rad));
    assert!(spatial.is_perpendicular(&Direction3::new(0.0, 0.0, 1.0), tolerance_rad));
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= expected.abs() * 8.0 * f64::EPSILON,
        "实际{actual:e}，解析值{expected:e}"
    );
}

#[test]
fn f64_area_and_volume_match_independent_analytic_values() {
    for radius_m in [1.0e-6_f64, 1.0, 1000.0] {
        let height_m = radius_m * 2.0;
        let sphere = Sphere::new(Point3::origin(), radius_m);
        close(
            sphere.surface_area(),
            4.0 * core::f64::consts::PI * radius_m * radius_m,
        );
        close(
            sphere.volume(),
            (4.0 / 3.0) * core::f64::consts::PI * radius_m.powi(3),
        );
        let cylinder = Cylinder::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            radius_m,
            height_m,
        );
        close(
            cylinder.volume(),
            core::f64::consts::PI * radius_m * radius_m * height_m,
        );
        close(
            cylinder.lateral_area(),
            2.0 * core::f64::consts::PI * radius_m * height_m,
        );
        close(
            cylinder.surface_area(),
            2.0 * core::f64::consts::PI * radius_m * (radius_m + height_m),
        );
    }
}

#[test]
fn sphere_area_volume_ratio_preserves_native_f64_coefficient() {
    for radius_m in [1.0e-6_f64, 1.0, 1000.0] {
        let sphere = Sphere::new(Point3::origin(), radius_m);
        // 球的3V/(Ar)=1；π在比例中抵消，独立暴露4/3提前按f32舍入。
        close(
            3.0 * sphere.volume() / (sphere.surface_area() * radius_m),
            1.0,
        );
    }
}

#[test]
fn f32_geometric_quantity_bits_keep_original_expression_behavior() {
    for radius_m in [1.0e-6_f32, 1.0, 1000.0] {
        let sphere = Sphere::new(Point3::origin(), radius_m);
        let original_area = 4.0 * core::f32::consts::PI * radius_m * radius_m;
        let original_volume =
            (4.0_f32 / 3.0) * core::f32::consts::PI * radius_m * radius_m * radius_m;
        assert_eq!(sphere.surface_area().to_bits(), original_area.to_bits());
        assert_eq!(sphere.volume().to_bits(), original_volume.to_bits());
    }
}
