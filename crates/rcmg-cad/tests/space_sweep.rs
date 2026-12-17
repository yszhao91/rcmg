//! 非共面折线双孔扫掠，验证 B-Rep、参数曲线、共享轨道和体积。
use SweepCorner::{Fillet, Join};
use rcmg_cad::api::modeling::generated::{
    ExactPolylineSweepRequest, ExactSweepResult, SweepCorner, sweep_exact_polyline,
};
use rcmg_core::{XY, XYZ};
use rcmg_curve::offset::stroke::OffsetJoin::*;
use rcmg_geometry::Polygon2;
use rcmg_topo::{
    CurveGeometry, EdgeOrientation, FaceOrientation, SurfaceGeometry, tessellate_brep,
};
use std::collections::BTreeMap;

type P = XYZ<f64>;
fn rect(l: f64, r: f64, h: f64) -> Polygon2<f64> {
    Polygon2::new(vec![
        XY::new(l, -h),
        XY::new(r, -h),
        XY::new(r, h),
        XY::new(l, h),
    ])
}
fn run(path: &[P], styles: &[SweepCorner]) -> Result<ExactSweepResult, &'static str> {
    sweep_exact_polyline(ExactPolylineSweepRequest {
        profile: &[
            rect(-3., 3., 1.5),
            rect(-2.5, -0.25, 1.),
            rect(0.25, 2.5, 1.),
        ],
        path_m: path,
        profile_x: -P::X,
        corners: styles,
        path_source: "twin",
        tolerance_m: 1e-5,
    })
}
fn route() -> [P; 4] {
    [
        P::new(0., 0., 10.),
        P::ZERO,
        P::new(-14., 0., 0.),
        P::new(-14., 6., -8.),
    ]
}
fn check(result: &ExactSweepResult) -> f64 {
    let t = &result.topology;
    t.validate().unwrap();
    assert_eq!((t.shells.len(), t.solids.len()), (1, 1));
    assert_eq!(
        t.faces.iter().filter(|f| f.inner_loops.len() == 2).count(),
        2
    );
    assert_eq!(
        t.vertices.len() as isize - t.edges.len() as isize + t.faces.len() as isize - 4,
        -2
    );
    let mut counts = vec![[0_usize; 2]; t.edges.len()];
    for face in &t.faces {
        for &ring in std::iter::once(&face.outer_loop).chain(&face.inner_loops) {
            let edges = &t.loops[ring.0].edges;
            for (slot, e) in edges.iter().enumerate() {
                let edge = &t.edges[e.edge_id.0];
                let next = edges[(slot + 1) % edges.len()];
                let other = &t.edges[next.edge_id.0];
                let reversed = e.orientation == EdgeOrientation::Reversed;
                assert_ne!(edge.start_vertex, edge.end_vertex);
                assert_eq!(
                    if reversed {
                        edge.start_vertex
                    } else {
                        edge.end_vertex
                    },
                    if next.orientation == EdgeOrientation::Reversed {
                        other.end_vertex
                    } else {
                        other.start_vertex
                    }
                );
                counts[e.edge_id.0]
                    [usize::from(reversed ^ (face.orientation == FaceOrientation::Reversed))] += 1;
                // 在原生参数中交叉核对每条三维边与两侧面，共用轴点也须吻合。
                let pc = t.pcurve(face.id, ring, slot).unwrap();
                let (a, b) = edge.parameter_range;
                for s in [a, 0.5 * (a + b), b] {
                    let [u, v] = pc.curve.evaluate(s).unwrap();
                    let p = match &face.surface {
                        SurfaceGeometry::Plane(plane) => plane.evaluate(u, v),
                        SurfaceGeometry::CurveRevolution {
                            profile,
                            axis_origin,
                            axis_direction,
                            ..
                        } => {
                            let q = rcmg_topo::evaluate_curve(profile, u);
                            *axis_origin
                                + rcmg_core::Quat::from_axis_angle(*axis_direction, v)
                                    * (q - *axis_origin)
                        }
                        _ => unreachable!(),
                    };
                    let error = (p - rcmg_topo::evaluate_curve(&edge.curve, s)).length();
                    assert!(
                        error <= 1e-5,
                        "face={:?}, slot={slot}, t={s}, residual={error}",
                        face.id
                    );
                }
            }
        }
    }
    assert!(counts.iter().all(|v| *v == [1, 1]));
    let mesh = tessellate_brep(t, Default::default()).unwrap();
    let mut edges = BTreeMap::new();
    let mut volume = 0.;
    let key = |p: XYZ<f32>| [p.x, p.y, p.z].map(|x| if x == 0. { 0 } else { x.to_bits() });
    for &[a, b, c] in &mesh.triangles {
        let [a, b, c] = [a, b, c].map(|i| mesh.vertices[i]);
        volume += f64::from(a.dot(b.cross(c))) / 6.;
        for (u, v) in [(a, b), (b, c), (c, a)] {
            assert_ne!(key(u), key(v));
            *edges.entry((key(u), key(v))).or_insert(0usize) += 1;
        }
    }
    let missing = edges
        .iter()
        .filter(|((a, b), n)| **n != 1 || edges.get(&(*b, *a)) != Some(&1))
        .count();
    println!(
        "faces={} edges={} triangles={} volume={volume} missing={missing}",
        t.faces.len(),
        t.edges.len(),
        mesh.triangles.len()
    );
    if missing > 0 {
        for ((a, b), _) in edges
            .iter()
            .filter(|((a, b), n)| **n != 1 || edges.get(&(*b, *a)) != Some(&1))
            .take(4)
        {
            println!(
                "unpaired {:?} {:?}",
                a.map(f32::from_bits),
                b.map(f32::from_bits)
            );
        }
    }
    assert_eq!(missing, 0);
    assert!(volume > 0.);
    volume
}

#[test]
fn analytic_round_and_fillet_are_distinct() {
    let path = route();
    let p = &path[..3];
    for (style, origin, expected) in [
        (
            Join(Round),
            XYZ::ZERO,
            216. - 14.625 * (1. - std::f64::consts::FRAC_PI_4),
        ),
        (
            Fillet { radius_m: 5. },
            XYZ::new(-5., 0., 5.),
            9. * (14. + 5. * std::f64::consts::FRAC_PI_2),
        ),
    ] {
        let result = run(p, &[style]).unwrap();
        let t = &result.topology;
        let mut rails = Vec::new();
        let mut revolved = 0;
        for f in &t.faces {
            if let SurfaceGeometry::CurveRevolution { axis_origin, .. } = f.surface {
                assert!((axis_origin - origin).length() < 1e-5);
                revolved += 1;
            }
        }
        for edge in &t.edges {
            if let CurveGeometry::CircularArc {
                radius,
                center,
                normal,
                reference_direction,
                end_angle,
                ..
            } = edge.curve
            {
                assert!((center.x - origin.x).abs() < 1e-5 && (center.z - origin.z).abs() < 1e-5);
                assert!((end_angle - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
                assert!((normal.cross(reference_direction) + XYZ::Z).length() < 1e-6);
                let end = t.vertices[edge.end_vertex.0].point;
                assert!((normal.cross((end - center) / radius) + XYZ::X).length() < 1e-5);
                rails.push(radius);
            }
        }
        rails.sort_by(f32::total_cmp);
        if style == Join(Round) {
            assert_eq!(revolved, 7);
            assert_eq!(rails.len(), 6);
            assert_eq!(rails[5], 3.);
        } else {
            assert_eq!(revolved, 12);
            assert_eq!(rails.len(), 12);
            assert_eq!((rails[0], rails[11]), (2., 8.));
        }
        assert!((check(&result) - expected).abs() < 0.06);
    }
}

#[test]
fn noncoplanar_hollow_route() {
    let path = route();
    for style in [
        Join(Miter { limit: 2. }),
        Join(Round),
        Join(Square),
        Join(Bevel),
        Fillet { radius_m: 5. },
    ] {
        println!("style {style:?}");
        let volume = check(&run(&path, &[style]).unwrap());
        if style == Join(Miter { limit: 2. }) {
            assert!((volume - 306.).abs() < 0.001);
        }
        if style == (Fillet { radius_m: 5. }) {
            assert!((volume - 9. * (14. + 5. * std::f64::consts::PI)).abs() < 0.09);
        }
    }
    check(&run(&path, &[Join(Round), Fillet { radius_m: 5. }]).unwrap());
    check(&run(&path, &[Join(Square), Join(Bevel)]).unwrap());
    let limited = check(&run(&path, &[Join(Miter { limit: 1.1 })]).unwrap());
    let square = check(&run(&path, &[Join(Square)]).unwrap());
    assert_eq!(limited, square);
}

#[test]
fn invalid_routes_and_envelopes_fail_atomically() {
    let p = route();
    for radius_m in [0., f64::NAN, 2.9, 3., 8., 11.] {
        assert!(run(&p, &[Fillet { radius_m }]).is_err());
    }
    for path in [
        vec![p[0], p[1], p[0]],
        vec![p[0], p[0]],
        vec![p[0], p[1], P::new(-2., 0., 0.)],
        vec![p[0], p[1], p[2], P::new(-14., 0., 6.), P::new(4., 0., 6.)],
    ] {
        assert!(run(&path, &[Join(Round)]).is_err());
    }
    assert!(run(&p, &[]).is_err());
}

#[test]
fn oblique_route_and_touching_tangents() {
    let p = [
        P::new(2.5, -0.8, 12.),
        P::ZERO,
        P::new(-16., 3., -1.),
        P::new(-23., -2., -13.),
    ];
    for j in [
        Join(Round),
        Join(Square),
        Join(Bevel),
        Join(Miter { limit: 2. }),
        Fillet { radius_m: 5. },
    ] {
        println!("oblique {j:?}");
        check(&run(&p, &[j]).unwrap());
    }
    // 两切点恰好落在原始端点，路径只剩一段旋转，不允许零长直段。
    let elbow = [P::Z * 12., P::ZERO, -P::X * 12.];
    let body = run(&elbow, &[Fillet { radius_m: 12. }]).unwrap();
    assert_eq!(body.topology.faces.len(), 14);
    assert!((check(&body) - 54. * std::f64::consts::PI).abs() < 0.04);
}
