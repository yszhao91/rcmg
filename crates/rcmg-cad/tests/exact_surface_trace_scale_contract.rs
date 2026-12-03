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
}
