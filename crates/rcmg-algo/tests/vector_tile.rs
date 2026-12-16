use rcmg_algo::vector_tile::VectorClipTile;
use rcmg_core::XY;
use rcmg_geometry::Polygon2;

fn rect(x: f64, z: f64, w: f64, h: f64) -> Polygon2<f64> {
    Polygon2::new(vec![
        XY::new(x, z),
        XY::new(x + w, z),
        XY::new(x + w, z + h),
        XY::new(x, z + h),
    ])
}

#[test]
fn shared_border_overlap_hole_and_island() {
    let mut hole = rect(28., 16., 8., 24.);
    hole.vertices.reverse();
    let source = [rect(-10., 8., 66., 44.), hole, rect(32., 24., 40., 36.)];
    for side in [1, 2, 8, 16, 64] {
        let mut area = 0.;
        for i in 0..2 {
            let start = (i * 32) as f64;
            let tile =
                VectorClipTile::build(&source, [start, 0.], [start + 32., 64.], side, 200000)
                    .unwrap();
            area += tile.area_m2();
            for j in 0..256 {
                for k in 0..128 {
                    let x = start + k as f64 * 0.25;
                    let y = j as f64 * 0.25;
                    let inside = (x < 56.
                        && (8.0..52.).contains(&y)
                        && !((28.0..36.).contains(&x) && (16.0..40.).contains(&y)))
                        || (x >= 32. && (24.0..60.).contains(&y));
                    assert_eq!(tile.covers([x, y]), Some(inside), "{side} {x} {y}");
                }
            }
            assert_eq!(tile.covers([start + 32., 0.]), None);
        }
        assert!((area - (56. * 44. - 8. * 24. + 4. * 16. + 8. * 36. + 24. * 8.)).abs() < 1e-8);
    }
}

#[test]
fn interior_and_empty_pages_need_no_edge_reads() {
    let source = [rect(-100., -100., 200., 200.)];
    for (origin, inside) in [(0., true), (150., false)] {
        let t = VectorClipTile::build(&source, [origin, 0.], [origin + 10., 10.], 8, 196).unwrap();
        assert_eq!(t.max_edges_per_cell(), 0);
        assert_eq!(t.covers([origin + 4., 2.]), Some(inside));
        assert_eq!(t.covers([f64::NAN, 0.]), None);
    }
}

#[test]
fn diagonal_at_world_scale_and_capacity_rejection() {
    let m = 1737400.;
    let tri = Polygon2::new(vec![
        XY::new(m, m),
        XY::new(m + 4., m),
        XY::new(m + 4., m + 4.),
    ]);
    let a = [m, m];
    let b = [m + 4., m + 4.];
    let rings = [tri];
    for s in [0, 3, 128] {
        assert!(VectorClipTile::build(&rings, a, b, s, 10000).is_err());
    }
    assert!(VectorClipTile::build(&rings, a, b, 8, 196).is_err());
    let t = VectorClipTile::build(&rings, a, b, 8, 20000).unwrap();
    for j in 1..400 {
        let z = m + j as f64 * 0.01;
        for v in [-0.0001, 0.0001] {
            assert_eq!(t.covers([z + v, z]), Some(v > 0.));
        }
    }
}

/// 100 km 合成变宽带，每 100 m 一页，只给出两个边缘端点，片内按直边连接。
#[test]
fn hundred_kilometre_strip_in_independent_pages() {
    let mut total = 0.;
    let mut expected = 0.;
    let mut bytes = 0;
    let mut worst = 0;
    let mut elapsed = Vec::new();
    let width = |i: usize| 10. + (i % 13) as f64;
    for i in 0..1000 {
        let x = i as f64 * 100.;
        let (u, v) = (width(i), width(i + 1));
        let shape = Polygon2::new(vec![
            XY::new(x, -u),
            XY::new(x + 100., -v),
            XY::new(x + 100., v),
            XY::new(x, u),
        ]);
        let start = std::time::Instant::now();
        let t = VectorClipTile::build(&[shape], [x, -32.], [x + 100., 32.], 16, 65536).unwrap();
        elapsed.push(start.elapsed().as_secs_f64() * 1e6);
        total += t.area_m2();
        expected += 100. * (u + v);
        bytes += t.words().len() * 4;
        worst = worst.max(t.max_edges_per_cell());
        for j in 0..=9 {
            let s = j as f64 * 0.1;
            let z = u + (v - u) * s;
            for offset in [-0.01, 0.01] {
                assert_eq!(t.covers([x + 100. * s, z + offset]), Some(offset < 0.));
            }
        }
    }
    elapsed.sort_by(f64::total_cmp);
    assert!((total - expected).abs() < 1e-7);
    println!(
        "pages=1000 area_m2={total} bytes={bytes} max_edges={worst} build_us p50={} p95={} p99={} max={}",
        elapsed[499], elapsed[949], elapsed[989], elapsed[999]
    );
}
