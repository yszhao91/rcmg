//! 通用曲面交线在非单位世界坐标下的数值误差契约。

use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::{
    ExactFacePairIntersectionOptions, ExactFacePairRelation, intersect_analytic_face_pair,
};
use rcmg_core::XYZ;
use rcmg_surface::ToroidalSurface;
use rcmg_topo::SurfaceGeometry;

#[test]
fn torus_plane_trace_respects_coordinate_scale_roundoff_floor() {
    let center = XYZ::new(128.0, 0.0, 0.0);
    // 复用圆柱侧面的完整周期矩形 p-curve 域，再替换解析支撑面。这样夹具只
    // 测试通用追踪器，不依赖旋转特征是否提前规范化为标准环面。
    let mut torus = ExactPrimitiveFactory::cylinder(
        center,
        XYZ::new(0.0, 0.0, 1.0),
        10.0,
        core::f32::consts::TAU,
        ExactPrimitiveOptions::default(),
    )
    .unwrap();
    let torus_face = torus
        .faces
        .iter()
        .find(|face| matches!(face.surface, SurfaceGeometry::Cylinder(_)))
        .map(|face| face.id)
        .expect("圆柱夹具必须包含完整周期侧面");
    torus.faces[torus_face.0].surface = SurfaceGeometry::Torus(ToroidalSurface::new(
        center,
        XYZ::new(0.0, 0.0, 1.0),
        10.0,
        2.0,
    ));
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(108.0, -20.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .unwrap();
    let slab =
        ExactPrimitiveFactory::cuboid(frame, [40.0, 40.0, 1.0], ExactPrimitiveOptions::default())
            .unwrap();
    let plane_face = slab
        .faces
        .iter()
        .find(|face| match face.surface {
            SurfaceGeometry::Plane(plane) => {
                (plane.origin.z - 1.0).abs() <= 1.0e-6
                    && plane.u_axis.cross(plane.v_axis).normalize().z.abs() > 0.9
            }
            _ => false,
        })
        .map(|face| face.id)
        .expect("薄板必须包含 z=1 平面");

    let mut options = ExactFacePairIntersectionOptions::default();
    // 两条闭合交线不应因沿自适应网格重复命中而消耗数千个种子。
    options.numerical.maximum_seeds = 512;
    let intersection =
        intersect_analytic_face_pair(&torus, torus_face, &slab, plane_face, options).unwrap();
    assert_eq!(intersection.relation, ExactFacePairRelation::Transverse);
    assert!(intersection.curves.len() >= 2);
    // z=1与R=10/r=2环面只有两个圆形支撑分支；参数缝可能切成多个区间，
    // 但不能把同一支撑交线因稀疏样点漏判反复追踪成数十个不同样条。
    let mut supports: Vec<&rcmg_cad::ExactIntersectionCurve3> = Vec::new();
    for entry in &intersection.curves {
        if !supports.contains(&&entry.curve) {
            supports.push(&entry.curve);
        }
    }
    assert_eq!(supports.len(), 2);
    // 两个不同存储对象不能代替两个物理分支：z=1时必须分别位于R=10内外。
    let mut physical_branches = Vec::new();
    for support in &supports {
        let rcmg_cad::ExactIntersectionCurve3::Spline(spline) = support else {
            panic!("本夹具必须实际进入通用数值交线追踪路径");
        };
        let start = spline.segments()[0][0];
        let outside = (f64::from(start.x) - 128.0).hypot(f64::from(start.y)) > 10.0;
        for segment in spline.segments() {
            for point in [segment[0], segment[3]] {
                let radius = (f64::from(point.x) - 128.0).hypot(f64::from(point.y));
                assert_eq!(radius > 10.0, outside, "同一闭环不能混合内外两个物理分支");
                assert!(
                    (f64::from(point.z) - 1.0).abs()
                        <= f64::from(options.numerical.trace.geometric_tolerance)
                );
            }
        }
        physical_branches.push(outside);
    }
    physical_branches.sort_unstable();
    assert_eq!(physical_branches, [false, true]);
    for support in supports {
        if let rcmg_cad::ExactIntersectionCurve3::Spline(spline) = support {
            assert!(spline.is_closed());
            for segment in spline.segments() {
                for point in [segment[0], segment[3]] {
                    // 原生f32存储精确提升到f64，以环面的解析管道距离独立核对漂移。
                    let x = f64::from(point.x) - 128.0;
                    let y = f64::from(point.y);
                    let z = f64::from(point.z);
                    let radial = (x * x + y * y).sqrt() - 10.0;
                    let deviation = ((radial * radial + z * z).sqrt() - 2.0).abs();
                    assert!(
                        deviation <= f64::from(options.numerical.deduplication_tolerance),
                        "追踪端点偏差{deviation}m不得超过原种子去重容差"
                    );
                }
            }
        }
    }
}
