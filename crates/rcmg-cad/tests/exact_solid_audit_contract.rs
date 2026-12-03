//! 精确实体商业审计必须统一覆盖拓扑、壳方向、孤立对象和正体积。

use rcmg_cad::exact::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion, extrude_exact_regions,
};
use rcmg_cad::exact_primitives::{
    ExactPrimitiveFactory, ExactPrimitiveFrame, ExactPrimitiveOptions,
};
use rcmg_cad::{ExactSolidAuditIssue, ExactSolidAuditOptions, audit_exact_solid};
use rcmg_core::XYZ;
use rcmg_topo::{
    CurveGeometry, EdgeOrientation, FaceOrientation, TessellationOptions, tessellate_brep,
};

fn cuboid() -> rcmg_topo::BRepTopology {
    let frame = ExactPrimitiveFrame::from_xy(
        XYZ::new(-5.0, -4.0, -3.0),
        XYZ::new(1.0, 0.0, 0.0),
        XYZ::new(0.0, 1.0, 0.0),
    )
    .expect("标准正交坐标架必须有效");
    ExactPrimitiveFactory::cuboid(frame, [10.0, 8.0, 6.0], ExactPrimitiveOptions::default())
        .expect("长方体必须可构造")
}

fn cylinder() -> rcmg_topo::BRepTopology {
    ExactPrimitiveFactory::cylinder(
        XYZ::new(0.0, 0.0, -3.0),
        XYZ::new(0.0, 0.0, 1.0),
        2.0,
        6.0,
        ExactPrimitiveOptions::default(),
    )
    .expect("标准圆柱必须可构造")
}

fn rectangular_profile() -> ExactProfileRegion {
    let points = [
        XYZ::new(-5.0, -4.0, 0.0),
        XYZ::new(5.0, -4.0, 0.0),
        XYZ::new(5.0, 4.0, 0.0),
        XYZ::new(-5.0, 4.0, 0.0),
    ];
    let edges = (0..points.len())
        .map(|index| {
            let start = points[index];
            let end = points[(index + 1) % points.len()];
            ExactProfileEdge {
                source_name: format!("edge_{index}"),
                start,
                end,
                curve: CurveGeometry::Line { start, end },
                parameter_range: (0.0, 1.0),
            }
        })
        .collect();
    ExactProfileRegion {
        source_name: "rectangle".into(),
        outer: ExactProfileLoop {
            source_name: "outer".into(),
            edges,
        },
        holes: Vec::new(),
    }
}

fn reverse_profile(mut region: ExactProfileRegion) -> ExactProfileRegion {
    region.outer.edges.reverse();
    for edge in &mut region.outer.edges {
        core::mem::swap(&mut edge.start, &mut edge.end);
        core::mem::swap(&mut edge.parameter_range.0, &mut edge.parameter_range.1);
    }
    region
}

fn reverse_curve_parameters(mut region: ExactProfileRegion) -> ExactProfileRegion {
    for edge in &mut region.outer.edges {
        if let CurveGeometry::Line { start, end } = &mut edge.curve {
            core::mem::swap(start, end);
        }
        edge.parameter_range = (1.0, 0.0);
    }
    region
}

fn boundary_signed_volume(topology: &rcmg_topo::BRepTopology) -> f64 {
    let mesh = tessellate_brep(topology, TessellationOptions::for_viewport_extent(10.0))
        .expect("精确闭壳必须可三角化");
    mesh.triangles
        .iter()
        .map(|triangle| {
            let a = mesh.vertices[triangle[0]];
            let b = mesh.vertices[triangle[1]];
            let c = mesh.vertices[triangle[2]];
            f64::from(a.dot(b.cross(c))) / 6.0
        })
        .sum()
}

#[test]
fn closed_oriented_manifold_reports_positive_volume() {
    let report = audit_exact_solid(&cuboid(), ExactSolidAuditOptions::default());
    assert!(
        report.is_valid(),
        "有效长方体不应产生审计问题: {:?}; 拓扑诊断: {:?}",
        report.issues,
        report.topology.issues
    );
    assert!(report.topology.shells.iter().all(|shell| {
        shell.closed && shell.manifold && shell.orientable && shell.connected_components == 1
    }));
    let mass = report.mass_properties.expect("有效实体必须有质量属性");
    assert!(mass.boundary_signed_volume > 0.0);
    assert!((mass.volume - 480.0).abs() < 1.0e-3);
}

#[test]
fn globally_inverted_boundary_is_rejected() {
    let mut topology = cuboid();
    for face in &mut topology.faces {
        face.orientation = match face.orientation {
            FaceOrientation::Forward => FaceOrientation::Reversed,
            FaceOrientation::Reversed => FaceOrientation::Forward,
        };
    }
    let report = audit_exact_solid(&topology, ExactSolidAuditOptions::default());
    assert!(
        report
            .issues
            .contains(&ExactSolidAuditIssue::InvertedBoundary)
    );
    assert!(
        report
            .mass_properties
            .expect("反向闭壳仍应返回可诊断的质量属性")
            .boundary_signed_volume
            < 0.0
    );
}

#[test]
fn analytic_cylinder_is_closed_oriented_manifold() {
    let report = audit_exact_solid(&cylinder(), ExactSolidAuditOptions::default());
    assert!(
        report.is_valid(),
        "有效圆柱不应产生审计问题: {:?}; 拓扑诊断: {:?}",
        report.issues,
        report.topology.issues
    );
}

#[test]
fn exact_extrude_preserves_outward_boundary_for_both_directions() {
    for (distance, reverse_input, reverse_parameters) in [
        (-6.0, false, false),
        (6.0, false, false),
        (-6.0, true, false),
        (6.0, true, false),
        (-6.0, false, true),
        (6.0, false, true),
        (-6.0, true, true),
        (6.0, true, true),
    ] {
        let mut profile = rectangular_profile();
        if reverse_parameters {
            profile = reverse_curve_parameters(profile);
        }
        if reverse_input {
            profile = reverse_profile(profile);
        }
        let result = extrude_exact_regions(
            &[profile],
            XYZ::ZERO,
            XYZ::new(1.0, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, distance),
            1.0e-5,
        )
        .unwrap_or_else(|error| {
            panic!(
                "正向和反向拉伸都必须有效: distance={distance}, reverse_input={reverse_input}, reverse_parameters={reverse_parameters}, error={error}"
            )
        });
        let volume = boundary_signed_volume(&result.topology);
        assert!(
            volume > 0.0,
            "输入绕向、曲线参数和拉伸方向不得反转闭壳边界，distance={distance}, reverse_input={reverse_input}, reverse_parameters={reverse_parameters}, signed_volume={volume}"
        );
    }
}

#[test]
fn duplicate_face_reference_and_orphan_are_rejected() {
    let mut topology = cuboid();
    let duplicate = topology.shells[0].faces[0];
    topology.shells[0].faces.push(duplicate);
    topology.add_vertex(XYZ::new(100.0, 100.0, 100.0));
    let report = audit_exact_solid(&topology, ExactSolidAuditOptions::default());
    assert!(!report.is_valid());
    assert!(report.issues.iter().any(|issue| matches!(
        issue,
        ExactSolidAuditIssue::TopologyErrors { count } if *count >= 2
    )));
}

#[test]
fn inconsistent_face_edge_orientation_is_rejected() {
    let mut topology = cuboid();
    let face = topology.shells[0].faces[0];
    let loop_id = topology.faces[face.0].outer_loop;
    let occurrence = &mut topology.loops[loop_id.0].edges[0];
    occurrence.orientation = match occurrence.orientation {
        EdgeOrientation::Forward => EdgeOrientation::Reversed,
        EdgeOrientation::Reversed => EdgeOrientation::Forward,
    };
    let report = audit_exact_solid(&topology, ExactSolidAuditOptions::default());
    assert!(!report.is_valid());
    assert!(report.topology.error_count() > 0);
}

#[test]
fn expected_solid_count_and_invalid_tolerance_are_explicit() {
    let topology = cuboid();
    let count = audit_exact_solid(
        &topology,
        ExactSolidAuditOptions {
            expected_solid_count: Some(2),
            ..ExactSolidAuditOptions::default()
        },
    );
    assert!(count.issues.contains(&ExactSolidAuditIssue::SolidCount {
        expected: Some(2),
        actual: 1,
    }));
    let tolerance = audit_exact_solid(
        &topology,
        ExactSolidAuditOptions {
            tolerance: f32::NAN,
            ..ExactSolidAuditOptions::default()
        },
    );
    assert_eq!(
        tolerance.issues,
        vec![ExactSolidAuditIssue::InvalidTolerance]
    );
}
