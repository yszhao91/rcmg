//! 原发生位置/周期差/真实分面与Plane slit的独立拓扑分类控制。
use super::*;
use crate::{BRepPCurve, EdgeId, EdgeOrientation, OrientedEdge, evaluate_curve};
use alloc::{format, vec, vec::Vec};
use rcmg_core::XYZ;
use rcmg_surface::PlaneSurface;

fn walls(count: usize) -> (BRepTopology, Vec<EdgeId>) {
    walls_at(count, 0.)
}
fn walls_at(count: usize, phase: f32) -> (BRepTopology, Vec<EdgeId>) {
    let mut t = BRepTopology::new();
    let profile = CurveGeometry::CircularArc {
        center: XYZ::new(0., 0., 0.),
        normal: XYZ::new(0., 0., 1.),
        reference_direction: XYZ::new(1., 0., 0.),
        radius: 1.,
        start_angle: phase,
        end_angle: phase + core::f32::consts::TAU,
    };
    let angles = (0..=count)
        .map(|i| phase + core::f32::consts::TAU * i as f32 / count as f32)
        .collect::<Vec<_>>();
    let base = angles[..count]
        .iter()
        .map(|&u| t.add_vertex(evaluate_curve(&profile, u)))
        .collect::<Vec<_>>();
    let top = angles[..count]
        .iter()
        .map(|&u| t.add_vertex(evaluate_curve(&profile, u) + XYZ::new(0., 0., 1.)))
        .collect::<Vec<_>>();
    let seams = (0..count)
        .map(|i| {
            let start = t.vertices[base[i].0].point;
            let end = t.vertices[top[i].0].point;
            t.add_edge(
                base[i],
                top[i],
                CurveGeometry::Line { start, end },
                (0., 1.),
            )
        })
        .collect::<Vec<_>>();
    for i in 0..count {
        let next = (i + 1) % count;
        let range = (angles[i], angles[i + 1]);
        let bottom = t.add_edge(base[i], base[next], profile.clone(), range);
        let mut upper = profile.clone();
        if let CurveGeometry::CircularArc { center, .. } = &mut upper {
            center.z += 1.;
        }
        let upper = t.add_edge(top[i], top[next], upper, range);
        let l = t.add_loop(true);
        for edge in [
            OrientedEdge::forward(bottom),
            OrientedEdge::forward(seams[next]),
            OrientedEdge::reversed(upper),
            OrientedEdge::reversed(seams[i]),
        ] {
            t.loops[l.0].add_edge(edge);
        }
        let f = t.add_face(
            SurfaceGeometry::CurveExtrusion {
                profile: profile.clone(),
                direction: XYZ::new(0., 0., 1.),
            },
            l,
        );
        let rows = [
            (bottom, [0., 0.], [1., 0.], range),
            (seams[next], [angles[i + 1], 0.], [0., 1.], (0., 1.)),
            (upper, [0., 1.], [1., 0.], range),
            (seams[i], [angles[i], 0.], [0., 1.], (0., 1.)),
        ];
        for (edge_index, (edge_id, origin, direction, parameter_range)) in
            rows.into_iter().enumerate()
        {
            t.add_pcurve(BRepPCurve {
                face_id: f,
                loop_id: l,
                edge_index,
                edge_id,
                curve: ParametricCurve2D::Line { origin, direction },
                parameter_range,
            });
        }
    }
    t.validate().unwrap();
    (t, seams)
}

mod reversed;

#[test]
fn phased_full_circle_requires_matching_native_ring_not_a_near_period() {
    for phase in [core::f32::consts::FRAC_PI_2, -0.75, 0.3, 2.7] {
        let (t, seams) = walls_at(1, phase);
        assert!(t.periodic_seam_edges()[seams[0].0], "phase {phase}");
        // 精确相差一周期的原路径本就不需要闭圆补证；以下专测新增的非零相位分支。
        if f64::from(phase + core::f32::consts::TAU) - f64::from(phase)
            == f64::from(core::f32::consts::TAU)
        {
            continue;
        }
        for mode in 0..4 {
            let mut invalid = t.clone();
            match mode {
                0 => {
                    if let ParametricCurve2D::Line { origin, .. } = &mut invalid.pcurves[3].curve {
                        origin[0] = origin[0].next_up().next_up();
                    }
                }
                1 => invalid.edges[1].end_vertex = invalid.edges[0].end_vertex,
                2 => {
                    invalid.pcurves[0].parameter_range.1 =
                        invalid.pcurves[0].parameter_range.1.next_down()
                }
                _ => {
                    if let ParametricCurve2D::Line { direction, .. } = &mut invalid.pcurves[0].curve
                    {
                        direction[0] = 0.5;
                    }
                }
            }
            // 上下两条闭圆都必须失去证明，不能用另一条有效圆边遮蔽负控。
            invalid.edges[2].degenerate = true;
            assert!(
                invalid.periodic_seam_edges().iter().all(|&v| !v),
                "phase {phase}, mode {mode}"
            );
        }
    }
}
#[test]
fn one_real_periodic_face_classifies_only_its_double_use_seam_without_removing_slots() {
    let (mut t, seams) = walls(1);
    let original = format!("{:?}", t);
    let mask = t.periodic_seam_edges();
    assert_eq!(mask.len(), t.edges.len());
    assert_eq!(mask.iter().filter(|&&v| v).count(), 1);
    assert!(mask[seams[0].0]);
    assert_eq!(format!("{:?}", t), original);
    t.faces[0].orientation = super::super::FaceOrientation::Reversed;
    t.loops[0].edges.reverse();
    for edge in &mut t.loops[0].edges {
        edge.orientation = match edge.orientation {
            EdgeOrientation::Forward => EdgeOrientation::Reversed,
            EdgeOrientation::Reversed => EdgeOrientation::Forward,
        };
    }
    for row in &mut t.pcurves {
        row.edge_index = 3 - row.edge_index;
    }
    assert_eq!(t.periodic_seam_edges(), mask);
}
#[test]
fn real_periodic_surface_face_splits_are_not_hidden_as_parameter_seams() {
    for count in [2, 4, 8] {
        let (t, _) = walls(count);
        assert!(t.periodic_seam_edges().iter().all(|&v| !v));
    }
}
#[test]
fn seam_requires_exact_two_native_pcurves_period_and_opposite_occurrence() {
    for mode in 0..8 {
        let (mut t, _) = walls(1);
        match mode {
            0 => t.loops[0].edges[3].orientation = EdgeOrientation::Forward,
            1 => t.pcurves.push(t.pcurves[1].clone()),
            2 => t.pcurves[1].parameter_range = (0., 0.5),
            3 => {
                if let ParametricCurve2D::Line { origin, .. } = &mut t.pcurves[3].curve {
                    origin[0] = f32::from_bits(1);
                }
            }
            4 => {
                if let ParametricCurve2D::Line { direction, .. } = &mut t.pcurves[1].curve {
                    direction[0] = f32::from_bits(1);
                }
            }
            5 => {
                if let ParametricCurve2D::Line { origin, .. } = &mut t.pcurves[1].curve {
                    origin[0] *= 2.;
                }
            }
            6 => {
                if let ParametricCurve2D::Line { direction, .. } = &mut t.pcurves[1].curve {
                    direction[1] = f32::NAN;
                }
            }
            _ => {
                let extra = t.loops[0].edges[1];
                t.loops[0].edges.push(extra);
            }
        }
        assert!(t.periodic_seam_edges().iter().all(|&v| !v), "mode {mode}");
    }
}
#[test]
fn planar_slit_two_opposite_uses_preserves_its_real_drawing_edge() {
    let mut t = BRepTopology::new();
    let points = [
        XYZ::new(0., 0., 0.),
        XYZ::new(4., 0., 0.),
        XYZ::new(4., 4., 0.),
        XYZ::new(0., 4., 0.),
        XYZ::new(2., 2., 0.),
    ];
    let vertices = points.map(|p| t.add_vertex(p));
    let mut edges = Vec::new();
    for (a, b) in [(0, 1), (1, 2), (2, 3), (3, 0), (1, 4)] {
        edges.push(t.add_edge(
            vertices[a],
            vertices[b],
            CurveGeometry::Line {
                start: points[a],
                end: points[b],
            },
            (0., 1.),
        ));
    }
    let l = t.add_loop(true);
    for edge in [
        OrientedEdge::forward(edges[0]),
        OrientedEdge::forward(edges[4]),
        OrientedEdge::reversed(edges[4]),
        OrientedEdge::forward(edges[1]),
        OrientedEdge::forward(edges[2]),
        OrientedEdge::forward(edges[3]),
    ] {
        t.loops[l.0].add_edge(edge);
    }
    let f = t.add_face(
        SurfaceGeometry::Plane(PlaneSurface::new(
            points[0],
            XYZ::new(1., 0., 0.),
            XYZ::new(0., 1., 0.),
        )),
        l,
    );
    for (index, use_edge) in t.loops[l.0].edges.clone().iter().enumerate() {
        let edge = &t.edges[use_edge.edge_id.0];
        let a = t.vertices[edge.start_vertex.0].point;
        let b = t.vertices[edge.end_vertex.0].point;
        t.add_pcurve(BRepPCurve {
            face_id: f,
            loop_id: l,
            edge_index: index,
            edge_id: use_edge.edge_id,
            curve: ParametricCurve2D::Line {
                origin: [a.x, a.y],
                direction: [b.x - a.x, b.y - a.y],
            },
            parameter_range: (0., 1.),
        });
    }
    t.validate().unwrap();
    assert_eq!(t.periodic_seam_edges(), vec![false; 5]);
}
