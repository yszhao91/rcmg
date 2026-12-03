//! 7cfd289ca已将同一完整圆的四条裁剪边组织为一个周期侧面，按真实全域验收。
use super::*;
use rcmg_cad::{ExactIntersectionCurve3, api::analysis::measurement::measure_face_area};
use rcmg_topo::CurveGeometry;

#[test]
fn original_circle_boundary_remains_whole_in_both_operand_orders_and_scales() {
    for (origin, radius) in [
        ([0., 0., 0.], 2.),
        ([4., 0., 0.], 1.),
        ([-8., 16., 0.], 0.5),
        ([32., -16., 8.], 4.),
    ] {
        let source = cylinder(origin, radius, 1., "original");
        let tool = cylinder([origin[0], origin[1], origin[2] + 1.], radius, 0.5, "tool");
        let cap = top(&source);
        let a = source.to_brep().unwrap();
        let b = tool.to_brep().unwrap();
        let sides: Vec<_> = b
            .topology
            .faces
            .iter()
            .filter(|f| matches!(f.surface, SurfaceGeometry::CurveExtrusion { .. }))
            .collect();
        assert_eq!(
            sides.len(),
            1,
            "整圆必须是单个原生侧面，不能再按四条trim边分Face"
        );
        let side = sides[0];
        let SurfaceGeometry::CurveExtrusion {
            profile:
                CurveGeometry::CircularArc {
                    start_angle,
                    end_angle,
                    ..
                },
            ..
        } = &side.surface
        else {
            panic!("必须保原生圆支撑")
        };
        let native_span = f64::from(*end_angle) - f64::from(*start_angle);
        assert!(
            (native_span - core::f64::consts::TAU).abs() * f64::from(radius)
                <= f64::from(source.tolerance)
        );
        let side_area = measure_face_area(&b.topology, side.id, Default::default()).unwrap();
        let expected_area = core::f64::consts::TAU * f64::from(radius) * 0.5;
        assert!(
            (side_area - expected_area).abs() <= f64::from(source.tolerance * radius),
            "origin={origin:?}, radius={radius}: side area={side_area}, expected={expected_area}"
        );
        let options = ExactFacePairIntersectionOptions {
            geometric_tolerance: source.tolerance,
            ..Default::default()
        };
        for reverse in [false, true] {
            let hit = if reverse {
                intersect_analytic_face_pair(&b.topology, side.id, &a.topology, cap, options)
            } else {
                intersect_analytic_face_pair(&a.topology, cap, &b.topology, side.id, options)
            }
            .unwrap();
            assert_eq!(
                hit.curves.len(),
                1,
                "唯一周期侧面必须保留完整边界: {origin:?}/{radius}/{reverse}/{hit:?}"
            );
            let section = &hit.curves[0];
            let ExactIntersectionCurve3::Circle(circle) = &section.curve else {
                panic!("应返回原生圆截线而非拟合折线: {section:?}")
            };
            assert!((circle.radius - radius).abs() <= source.tolerance);
            let expected_center = rcmg_core::XYZ::new(origin[0], origin[1], origin[2] + 1.0);
            assert!((circle.center - expected_center).length() <= source.tolerance);
            let interval = section.interval;
            let span = (f64::from(interval.end) - f64::from(interval.start)).abs();
            let length_error = (span - native_span.abs()).abs() * f64::from(radius);
            assert!(
                length_error <= f64::from(source.tolerance),
                "原全域跨度丢失: error={length_error}, origin={origin:?}, radius={radius}, reverse={reverse}, interval={interval:?}"
            );
            // 独立2πr oracle，不能只用生产profile声明与结果彼此自证。
            let circumference = span * f64::from(circle.radius);
            let expected = core::f64::consts::TAU * f64::from(radius);
            assert!((circumference - expected).abs() <= f64::from(source.tolerance));
            assert!(
                (section.curve.evaluate(interval.start) - section.curve.evaluate(interval.end))
                    .length()
                    <= source.tolerance,
                "整周期必须闭合"
            );
        }
    }
}
