//! 双孔管廊沿四分之一圆弧扫掠。单位 m。该探针只调用 RCMG 已有公开接口。
use rcmg_cad::{
    ExactProfileEdge, ExactProfileLoop, ExactProfileRegion,
    exact_sweep::{ExactSweepRequest, sweep_exact_regions_request},
};
use rcmg_core::XYZ;
use rcmg_topo::{CurveGeometry, tessellate_brep};
use std::f32::consts::FRAC_PI_2;
fn rect(name: &str, x0: f32, x1: f32, h: f32, inner: bool) -> ExactProfileLoop {
    let mut v = [
        XYZ::new(x0, -h, 0.),
        XYZ::new(x1, -h, 0.),
        XYZ::new(x1, h, 0.),
        XYZ::new(x0, h, 0.),
    ];
    if inner {
        v.reverse()
    }
    ExactProfileLoop {
        source_name: name.into(),
        edges: (0..4)
            .map(|i| {
                let start = v[i];
                let end = v[(i + 1) % 4];
                ExactProfileEdge {
                    source_name: format!("{name}/{i}"),
                    start,
                    end,
                    curve: CurveGeometry::Line { start, end },
                    parameter_range: (0., 1.),
                }
            })
            .collect(),
    }
}
#[test]
fn twin_duct_on_a_quarter_circle_has_two_openings_and_consistent_winding() {
    let region = ExactProfileRegion {
        source_name: "duct".into(),
        outer: rect("body", -3., 3., 1.5, false),
        holes: vec![
            rect("left", -2.5, -0.25, 1., true),
            rect("right", 0.25, 2.5, 1., true),
        ],
    };
    let result = sweep_exact_regions_request(ExactSweepRequest {
        regions: &[region],
        profile_origin: XYZ::new(0., 0., 0.),
        profile_u: XYZ::new(1., 0., 0.),
        profile_v: XYZ::new(0., 1., 0.),
        path_source: "axis",
        path: CurveGeometry::CircularArc {
            center: XYZ::new(-12., 0., 0.),
            normal: XYZ::new(0., -1., 0.),
            reference_direction: XYZ::new(1., 0., 0.),
            radius: 12.,
            start_angle: 0.,
            end_angle: FRAC_PI_2,
        },
        path_range: (0., FRAC_PI_2),
        path_closed: false,
        initial_rotation_radians: 0.,
        twist_radians: 0.,
        end_scale: 1.,
        tolerance: 1e-5,
    })
    .expect("双孔截面沿 R12 m 圆弧扫掠");
    let top = &result.topology;
    top.validate().unwrap();
    assert_eq!(
        (top.solids.len(), top.shells.len(), top.faces.len()),
        (1, 1, 14)
    );
    let caps: Vec<_> = top
        .faces
        .iter()
        .filter(|f| !f.inner_loops.is_empty())
        .collect();
    assert_eq!(caps.len(), 2);
    assert!(caps.iter().all(|c| c.inner_loops.len() == 2));
    println!("BRep solids=1 shells=1 faces=14 caps=2 inner_loops_per_cap=2");
    let mesh = tessellate_brep(top, Default::default()).expect("离散化应保留两端开口");
    println!("triangles={}", mesh.triangles.len());
    for cap in caps {
        let mut area = 0.;
        for (&[a, b, c], face) in mesh.triangles.iter().zip(&mesh.triangle_faces) {
            if *face != cap.id {
                continue;
            }
            let [a, b, c] = [a, b, c].map(|i| mesh.vertices[i]);
            let n = (b - a).cross(c - a);
            area += n.dot(n).sqrt() * 0.5;
        }
        println!("cap={} area_m2={}", cap.id.0, area);
        assert!((area - 9.).abs() < 1e-4);
    }

    // 单看两端开口面积无法发现内壁反向。每条有向边在邻面应恰有一条反向边。
    let mut edges = std::collections::BTreeMap::new();
    let mut volume = 0.0f64;
    for &[a, b, c] in &mesh.triangles {
        let [a, b, c] = [a, b, c].map(|i| mesh.vertices[i]);
        let key = |v: XYZ<f32>| [v.x, v.y, v.z].map(|x| (x * 100_000.).round() as i32);
        for (x, y) in [(a, b), (b, c), (c, a)] {
            *edges.entry((key(x), key(y))).or_insert(0u32) += 1;
        }
        volume += f64::from(a.dot(b.cross(c))) / 6.;
    }
    for (&(a, b), &count) in &edges {
        assert_ne!(a, b);
        assert_eq!(count, 1, "重复有向边 {a:?} -> {b:?}");
        assert_eq!(edges.get(&(b, a)), Some(&1));
    }
    // 以对称截面净面积乘中心线弧长。标准网格弦高为 0.001 m。
    let expected = 9. * 12. * std::f64::consts::FRAC_PI_2;
    println!("signed_volume_m3={volume} expected_m3={expected}");
    assert!((volume - expected).abs() < 0.03);
}
