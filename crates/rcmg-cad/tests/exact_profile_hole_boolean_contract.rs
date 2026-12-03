//! 带解析圆形内环的区域拉伸及后续贯穿孔回归。

#[path = "support/exact_profile_hole.rs"]
mod support;

use rcmg_cad::api::kernel::boolean::{
    ExactAnalyticBooleanPipelineOptions, ExactBooleanOperation, execute_brep_boolean,
};
use rcmg_cad::exact_primitives::{ExactPrimitiveFactory, ExactPrimitiveOptions};
use rcmg_cad::{
    ExactAnalyticSurface, ExactProfileEdge, ExactProfileLoop, ExactProfileRegion,
    ExactShellPointLocation, PreparedAnalyticRegion, extrude_exact_regions,
};
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, CurveGeometry, ExactBRepValidationOptions, SurfaceGeometry, TessellationOptions,
    tessellate_brep, validate_exact_brep,
};
use support::arrangement_style_mounting_plate_region;

const TOLERANCE: f32 = 1.0e-5;

#[test]
fn circular_inner_loop_extrusion_accepts_an_additional_through_hole() {
    let expected_holes = [
        (XYZ::new(-25.0, -12.5, 0.0), 5.0),
        (XYZ::new(25.0, -12.5, 0.0), 5.0),
        (XYZ::new(25.0, 12.5, 0.0), 5.0),
        (XYZ::new(-25.0, 12.5, 0.0), 5.0),
        (XYZ::new(0.0, 0.0, 0.0), 4.0),
    ];
    let target = extrude_exact_regions(
        &[mounting_plate_region(&expected_holes[..4])],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 8.0),
        TOLERANCE,
    )
    .expect("带四个解析圆形内环的区域必须可精确拉伸");
    target.topology.validate().expect("区域拉伸体拓扑必须有效");

    let cutter = ExactPrimitiveFactory::cylinder(
        XYZ::new(0.0, 0.0, -1.0),
        XYZ::new(0.0, 0.0, 1.0),
        4.0,
        10.0,
        ExactPrimitiveOptions::default(),
    )
    .expect("Ø8 贯穿孔刀具必须可构造");
    let result = execute_brep_boolean(
        &target.topology,
        &cutter,
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .expect("带既有圆孔的拉伸体必须支持后续精确贯穿孔");

    result.topology.validate().expect("贯穿孔结果拓扑必须有效");
    assert_eq!(result.topology.solids.len(), 1);
    assert_eq!(
        result.topology.shells.len(),
        1,
        "贯穿孔结果不得产生分离壳: shells={:?}, inner_shells={:?}",
        result
            .topology
            .shells
            .iter()
            .map(|shell| shell
                .faces
                .iter()
                .map(|face_id| {
                    let face = &result.topology.faces[face_id.0];
                    (
                        *face_id,
                        format!("{:?}", face.surface),
                        result.topology.loops[face.outer_loop.0].edges.len(),
                        face.inner_loops.len(),
                    )
                })
                .collect::<Vec<_>>())
            .collect::<Vec<_>>(),
        result.topology.solids[0].inner_shells
    );
    assert_closed_manifold(&result.topology);
    for (center, radius) in expected_holes {
        assert!(
            has_cylindrical_support(&result.topology, center, radius),
            "缺少孔轴 ({}, {})、半径 {} 的解析圆柱支撑面",
            center.x,
            center.y,
            radius
        );
    }
    assert_eq!(
        result
            .topology
            .faces
            .iter()
            .filter(|face| matches!(face.surface, SurfaceGeometry::Plane(_)))
            .map(|face| face.inner_loops.len())
            .max(),
        Some(5),
        "端面必须保留四个既有孔并增加中心贯穿孔"
    );

    let mesh = tessellate_brep(
        &result.topology,
        TessellationOptions::for_viewport_extent(100.0),
    )
    .expect("五孔精确实体必须可网格化");
    assert!(!mesh.triangles.is_empty());
    assert!(mesh.vertices.iter().all(|point| finite(*point)));
    assert!(mesh.triangles.iter().all(|indices| {
        let a = mesh.vertices[indices[0]];
        let b = mesh.vertices[indices[1]];
        let c = mesh.vertices[indices[2]];
        (b - a).cross(c - a).length() > 1.0e-8
    }));
}

#[test]
fn reversed_quarter_arc_profile_accepts_an_additional_through_hole() {
    let target = extrude_exact_regions(
        &[arrangement_style_mounting_plate_region()],
        XYZ::new(0.0, 0.0, 0.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
        XYZ::new(0.0, 0.0, 8.0),
        TOLERANCE,
    )
    .expect("草图排列器风格的四孔轮廓必须可拉伸");
    let shell = target.topology.solids[0].outer_shell;
    let material =
        PreparedAnalyticRegion::from_topology(&target.topology, &[shell], Default::default())
            .expect("四分之一圆孔壳必须可建立材料分类器");
    assert_eq!(
        material
            .classify_point(XYZ::new(0.0, 0.0, 4.0))
            .expect("安装板中心必须可分类"),
        ExactShellPointLocation::Inside
    );
    let cutter = ExactPrimitiveFactory::cylinder(
        XYZ::new(0.0, 0.0, -1.0),
        XYZ::new(0.0, 0.0, 1.0),
        4.0,
        10.0,
        ExactPrimitiveOptions::default(),
    )
    .expect("中心贯穿孔刀具必须可构造");
    let result = execute_brep_boolean(
        &target.topology,
        &cutter,
        ExactBooleanOperation::Difference,
        ExactAnalyticBooleanPipelineOptions::default(),
    )
    .expect("反向参数与四分之一圆孔不得破坏后续贯穿孔");
    assert_eq!(result.topology.solids.len(), 1);
    assert_closed_manifold(&result.topology);
}

fn mounting_plate_region(holes: &[(XYZ<f32>, f32)]) -> ExactProfileRegion {
    ExactProfileRegion {
        source_name: "mounting_plate".into(),
        outer: ExactProfileLoop {
            source_name: "outer".into(),
            edges: vec![
                line("outer/bottom", [-40.0, -25.0], [40.0, -25.0]),
                line("outer/right", [40.0, -25.0], [40.0, 25.0]),
                line("outer/top", [40.0, 25.0], [-40.0, 25.0]),
                line("outer/left", [-40.0, 25.0], [-40.0, -25.0]),
            ],
        },
        holes: holes
            .iter()
            .enumerate()
            .map(|(index, (center, radius))| circular_hole(index, *center, *radius))
            .collect(),
    }
}

fn line(name: &str, start: [f32; 2], end: [f32; 2]) -> ExactProfileEdge {
    let start = XYZ::new(start[0], start[1], 0.0);
    let end = XYZ::new(end[0], end[1], 0.0);
    ExactProfileEdge {
        source_name: name.into(),
        start,
        end,
        curve: CurveGeometry::Line { start, end },
        parameter_range: (0.0, 1.0),
    }
}

fn circular_hole(index: usize, center: XYZ<f32>, radius: f32) -> ExactProfileLoop {
    let right = center + XYZ::new(radius, 0.0, 0.0);
    let left = center - XYZ::new(radius, 0.0, 0.0);
    ExactProfileLoop {
        source_name: format!("hole/{index}"),
        edges: vec![
            circular_edge(
                format!("hole/{index}/lower"),
                center,
                radius,
                right,
                left,
                0.0,
                -core::f32::consts::PI,
            ),
            circular_edge(
                format!("hole/{index}/upper"),
                center,
                radius,
                left,
                right,
                -core::f32::consts::PI,
                -core::f32::consts::TAU,
            ),
        ],
    }
}

fn circular_edge(
    source_name: String,
    center: XYZ<f32>,
    radius: f32,
    start: XYZ<f32>,
    end: XYZ<f32>,
    start_angle: f32,
    end_angle: f32,
) -> ExactProfileEdge {
    ExactProfileEdge {
        source_name,
        start,
        end,
        curve: CurveGeometry::CircularArc {
            center,
            normal: XYZ::new(0.0, 0.0, 1.0),
            reference_direction: XYZ::new(1.0, 0.0, 0.0),
            radius,
            start_angle,
            end_angle,
        },
        parameter_range: (start_angle, end_angle),
    }
}

fn has_cylindrical_support(topology: &BRepTopology, center: XYZ<f32>, radius: f32) -> bool {
    topology.faces.iter().any(|face| {
        let Some(ExactAnalyticSurface::Cylinder(cylinder)) =
            ExactAnalyticSurface::from_geometry(&face.surface)
        else {
            return false;
        };
        let axis = cylinder.axis.normalize();
        let axis_parallel = axis.cross(XYZ::new(0.0, 0.0, 1.0)).length() <= TOLERANCE;
        let distance_to_axis = (center - cylinder.origin).cross(axis).length();
        axis_parallel
            && distance_to_axis <= TOLERANCE
            && (cylinder.radius - radius).abs() <= TOLERANCE
    })
}

fn assert_closed_manifold(topology: &BRepTopology) {
    let shell = &topology.shells[topology.solids[0].outer_shell.0];
    assert!(shell.closed);
    let report = validate_exact_brep(
        topology,
        ExactBRepValidationOptions {
            parameter_tolerance: TOLERANCE,
            reject_orphans: true,
            ..ExactBRepValidationOptions::default()
        },
    );
    assert!(report.is_valid(), "严格二流形审计失败: {report:#?}");
    assert!(
        report
            .shells
            .iter()
            .all(|analysis| { analysis.closed && analysis.manifold && analysis.orientable })
    );
}

fn finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}
