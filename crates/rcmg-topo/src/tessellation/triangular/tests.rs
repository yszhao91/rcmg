use alloc::{vec, vec::Vec};

use rcmg_core::XYZ;
use rcmg_curve::NurbsCurve;
use rcmg_surface::RationalTriangularBezierSurface;

use crate::{
    BRepPCurve, BRepTopology, CurveGeometry, FaceOrientation, OrientedEdge, ParametricCurve2D,
    SurfaceGeometry,
};

use super::super::{TessellationOptions, tessellate_brep, tessellate_face};

fn quadratic_surface() -> RationalTriangularBezierSurface {
    RationalTriangularBezierSurface::polynomial(
        2,
        vec![
            XYZ::new(0.0, 0.0, 0.0),
            XYZ::new(0.0, 0.5, 0.22),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.5, 0.0, 0.16),
            XYZ::new(0.5, 0.5, 0.31),
            XYZ::new(1.0, 0.0, 0.0),
        ],
    )
    .expect("二次三角面控制网应有效")
}

fn topology(surface: RationalTriangularBezierSurface) -> BRepTopology {
    let degree = surface.degree();
    let boundaries = [
        (
            [0.0, 0.0],
            [1.0, 0.0],
            (0..=degree)
                .map(|i| triangular_index(degree, i, 0))
                .collect::<Vec<_>>(),
        ),
        (
            [1.0, 0.0],
            [0.0, 1.0],
            (0..=degree)
                .map(|j| triangular_index(degree, degree - j, j))
                .collect(),
        ),
        (
            [0.0, 1.0],
            [0.0, 0.0],
            (0..=degree)
                .rev()
                .map(|j| triangular_index(degree, 0, j))
                .collect(),
        ),
    ];
    let controls = surface.control_points();
    let weights = surface.weights();
    let mut topology = BRepTopology::new();
    let vertices = [
        topology.add_vertex(controls[0]),
        topology.add_vertex(controls[triangular_index(degree, degree, 0)]),
        topology.add_vertex(controls[triangular_index(degree, 0, degree)]),
    ];
    let mut edges = Vec::new();
    for (index, (_, _, control_indices)) in boundaries.iter().enumerate() {
        edges.push(
            topology.add_edge(
                vertices[index],
                vertices[(index + 1) % 3],
                CurveGeometry::Nurbs(NurbsCurve::new(
                    control_indices
                        .iter()
                        .map(|control| controls[*control])
                        .collect(),
                    control_indices
                        .iter()
                        .map(|control| weights[*control])
                        .collect(),
                    core::iter::repeat_n(0.0, degree + 1)
                        .chain(core::iter::repeat_n(1.0, degree + 1))
                        .collect(),
                    degree,
                )),
                (0.0, 1.0),
            ),
        );
    }
    let loop_id = topology.add_loop(true);
    topology.loops[loop_id.0].edges = edges.iter().copied().map(OrientedEdge::forward).collect();
    let face_id = topology.add_face(SurfaceGeometry::RationalTriangularBezier(surface), loop_id);
    for (edge_index, ((start, end, _), edge_id)) in boundaries.into_iter().zip(edges).enumerate() {
        topology.add_pcurve(BRepPCurve {
            face_id,
            loop_id,
            edge_index,
            edge_id,
            curve: ParametricCurve2D::Line {
                origin: start,
                direction: [end[0] - start[0], end[1] - start[1]],
            },
            parameter_range: (0.0, 1.0),
        });
    }
    topology
}

fn triangular_index(degree: usize, i: usize, j: usize) -> usize {
    i * (degree + 1) - i * i.saturating_sub(1) / 2 + j
}

fn hidden_degree_four_bump() -> RationalTriangularBezierSurface {
    let degree = 4;
    let mut controls = Vec::new();
    for i in 0..=degree {
        for j in 0..=degree - i {
            let z = match (i, j) {
                (2, 1) => 1.0,
                (1, 2) => -1.0,
                _ => 0.0,
            };
            controls.push(XYZ::new(i as f32 / 4.0, j as f32 / 4.0, z));
        }
    }
    RationalTriangularBezierSurface::polynomial(degree, controls).expect("四次控制网应有效")
}

fn large_normal_turn_surface() -> RationalTriangularBezierSurface {
    let curve = [[0.0, 0.0], [2.0, 2.0], [-1.0, 2.0], [1.0, 0.0]];
    let degree = 3;
    let mut controls = Vec::new();
    for (i, curve_point) in curve.iter().enumerate().take(degree + 1) {
        for j in 0..=degree - i {
            controls.push(XYZ::new(
                curve_point[0],
                j as f32 / degree as f32,
                curve_point[1],
            ));
        }
    }
    RationalTriangularBezierSurface::polynomial(degree, controls).expect("大法向转角规则曲面应有效")
}

#[test]
fn quadratic_triangle_has_unique_boundaries_and_adaptive_error() {
    let topology = topology(quadratic_surface());
    let coarse = tessellate_face(
        &topology,
        crate::FaceId(0),
        TessellationOptions {
            chord_tolerance: 0.2,
            max_curve_depth: 8,
        },
    )
    .expect("宽松误差下应可网格化");
    let fine = tessellate_brep(
        &topology,
        TessellationOptions {
            chord_tolerance: 0.01,
            max_curve_depth: 8,
        },
    )
    .expect("严格误差下应自适应细分");
    assert!(fine.triangles.len() > coarse.len());
    assert_eq!(fine.triangles.len(), fine.triangle_faces.len());
    assert!(
        fine.triangles
            .iter()
            .flatten()
            .all(|index| *index < fine.vertices.len())
    );
    assert_eq!(
        topology
            .pcurves
            .iter()
            .filter(|item| item.face_id == crate::FaceId(0))
            .count(),
        3
    );
}

#[test]
fn triangle_tessellation_preserves_orientation_and_rigid_rotation() {
    let source = topology(quadratic_surface());
    let x_axis = XYZ::new(1.0, 1.0, 1.0).normalize();
    let y_axis = XYZ::new(1.0, -1.0, 0.0).normalize();
    let z_axis = x_axis.cross(y_axis).normalize();
    let rotate = |point: XYZ<f32>| x_axis * point.x + y_axis * point.y + z_axis * point.z;
    let rotated_surface = RationalTriangularBezierSurface::polynomial(
        2,
        quadratic_surface()
            .control_points()
            .iter()
            .copied()
            .map(rotate)
            .collect(),
    )
    .expect("旋转控制网应有效");
    let rotated = topology(rotated_surface);
    let options = TessellationOptions {
        chord_tolerance: 0.01,
        max_curve_depth: 8,
    };
    let first = tessellate_face(&source, crate::FaceId(0), options).expect("原面应可网格化");
    let second = tessellate_face(&rotated, crate::FaceId(0), options).expect("旋转面应可网格化");
    assert_eq!(first.len(), second.len());
    for (expected, actual) in first.iter().zip(&second) {
        for (point, transformed) in expected.iter().copied().map(rotate).zip(actual) {
            assert!((point - *transformed).length() <= 2.0e-5);
        }
    }

    let mut reversed = source;
    reversed.faces[0].orientation = FaceOrientation::Reversed;
    let forward_normal = (first[0][1] - first[0][0]).cross(first[0][2] - first[0][0]);
    let reversed_triangle =
        tessellate_face(&reversed, crate::FaceId(0), options).expect("反向面应可网格化")[0];
    let reversed_normal = (reversed_triangle[1] - reversed_triangle[0])
        .cross(reversed_triangle[2] - reversed_triangle[0]);
    assert!(forward_normal.dot(reversed_normal) < 0.0);
}

#[test]
fn duplicate_triangle_pcurve_is_rejected() {
    let mut topology = topology(quadratic_surface());
    topology.pcurves.push(topology.pcurves[0].clone());
    let error = tessellate_face(&topology, crate::FaceId(0), TessellationOptions::default())
        .expect_err("重复 PCurve 不得被静默接受");
    assert!(matches!(
        error,
        super::super::TessellationError::InvalidTrim(_)
    ));
}

#[test]
fn control_net_bound_refines_high_degree_bump_hidden_from_legacy_samples() {
    let surface = hidden_degree_four_bump();
    for uv in [[0.5, 0.0], [0.5, 0.5], [0.0, 0.5], [1.0 / 3.0; 2]] {
        assert!(surface.evaluate(uv[0], uv[1]).expect("采样应有效").z.abs() <= 1.0e-6);
    }
    assert!(surface.evaluate(0.5, 0.2).expect("内部采样应有效").z.abs() > 0.1);
    let triangles = tessellate_face(
        &topology(surface),
        crate::FaceId(0),
        TessellationOptions {
            chord_tolerance: 0.01,
            max_curve_depth: 8,
        },
    )
    .expect("控制网误差界必须驱动隐藏起伏细分");
    assert!(triangles.len() > 1, "旧中点和重心策略会错误地产生单三角形");
}

#[test]
fn high_degree_boundary_deviation_hidden_at_midpoint_is_rejected() {
    let surface = hidden_degree_four_bump();
    let mut topology = topology(surface.clone());
    let edge_id = topology.loops[0].edges[0].edge_id;
    let mut controls = match &topology.edges[edge_id.0].curve {
        CurveGeometry::Nurbs(curve) => curve.control_points().to_vec(),
        _ => panic!("测试边必须是 NURBS"),
    };
    controls[1].z = 1.0;
    controls[3].z = -1.0;
    let adversarial = NurbsCurve::new(
        controls,
        vec![1.0; 5],
        vec![0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0],
        4,
    );
    assert!(
        (adversarial.evaluate(0.5) - surface.evaluate(0.5, 0.0).expect("边界中点应有效")).length()
            <= 1.0e-6,
        "旧端点加中点位置检查看不见反对称边界起伏"
    );
    topology.edges[edge_id.0].curve = CurveGeometry::Nurbs(adversarial);
    let error = tessellate_face(&topology, crate::FaceId(0), TessellationOptions::default())
        .expect_err("与权威边界控制网不等价的高次边必须被拒绝");
    assert!(matches!(
        error,
        super::super::TessellationError::InvalidTrim(_)
    ));
}

#[test]
fn regular_surface_with_more_than_quarter_turn_of_normals_tessellates() {
    let surface = large_normal_turn_surface();
    let root_normal = surface
        .conservative_flatness_bound()
        .expect("根角点三角应有效")
        .corner_normal;
    let middle_normal = surface
        .evaluate_jet(0.5, 0.2)
        .expect("中部微分应正则")
        .normal;
    assert!(
        root_normal.dot(middle_normal) < 0.0,
        "反例必须让合法局部法向越过根角点法向的 90 度半球"
    );
    let triangles = tessellate_face(
        &topology(surface),
        crate::FaceId(0),
        TessellationOptions {
            chord_tolerance: 0.01,
            max_curve_depth: 10,
        },
    )
    .expect("局部 Jacobian 正则的曲面不得因根世界法向而被误拒绝");
    assert!(triangles.len() > 1);
}
