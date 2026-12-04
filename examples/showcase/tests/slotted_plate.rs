//! 贯穿孔与棱线的独立解析oracle；体积正确不能替代孔口/孔壁/显示分类正确。
use serde_json::{Value, json};
type Point = [f64; 3];
type Triangle = [Point; 3];

fn plate(slots: usize) -> Value {
    serde_json::from_str(
        &rcmg_showcase::run_example(
            "project-parametric-plate",
            &json!({
                "width_m":0.8,"height_m":0.5,"thickness_m":0.02,"slot_count":slots,
                "border_fraction":0.1,"slot_width_fraction":0.06
            })
            .to_string(),
        )
        .unwrap(),
    )
    .unwrap()
}

// 仅测试oracle：沿坐标轴投射，按投影三角形重心关系独立核对显示网格。
fn intersections(triangles: &[Triangle], point: Point, axis: usize) -> Vec<f64> {
    let u = (axis + 1) % 3;
    let v = (axis + 2) % 3;
    let mut hits = vec![];
    for [a, b, c] in triangles {
        let det = (b[v] - c[v]) * (a[u] - c[u]) + (c[u] - b[u]) * (a[v] - c[v]);
        if det.abs() < 1e-12 {
            continue;
        }
        let x = ((b[v] - c[v]) * (point[u] - c[u]) + (c[u] - b[u]) * (point[v] - c[v])) / det;
        let y = ((c[v] - a[v]) * (point[u] - c[u]) + (a[u] - c[u]) * (point[v] - c[v])) / det;
        if x >= -1e-7 && y >= -1e-7 && x + y <= 1. + 1e-7 {
            hits.push(x * a[axis] + y * b[axis] + (1. - x - y) * c[axis]);
        }
    }
    hits.sort_by(f64::total_cmp);
    hits.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    hits
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-5
}
fn holes(slots: usize) -> Vec<(f64, f64)> {
    (0..slots)
        .map(|i| {
            let x = 0.08 + 0.64 * (i + 1) as f64 / (slots + 1) as f64;
            (x - 0.024, x + 0.024)
        })
        .collect()
}

#[test]
fn through_slots_have_no_floor_and_retain_all_four_walls_and_surrounding_material() {
    for slots in [1, 3, 4] {
        let r = plate(slots);
        let triangles: Vec<Triangle> =
            serde_json::from_value(r["scene"]["triangles"].clone()).unwrap();
        for (lo, hi) in holes(slots) {
            let center = [(lo + hi) * 0.5, 0.251, 0.01];
            assert!(
                intersections(&triangles, center, 2).is_empty(),
                "hole contains a floor/cover"
            );
            let x = intersections(&triangles, center, 0);
            let y = intersections(&triangles, center, 1);
            assert!(
                x.iter().any(|&x| close(x, lo)) && x.iter().any(|&x| close(x, hi)),
                "missing X wall"
            );
            assert!(
                y.iter().any(|&y| close(y, 0.05)) && y.iter().any(|&y| close(y, 0.45)),
                "missing Y wall"
            );
        }
        let z = intersections(&triangles, [0.01, 0.251, 0.01], 2);
        assert_eq!(z.len(), 2);
        assert!(close(z[0], 0.) && close(z[1], 0.02));
        assert_eq!(r["summary"]["slot_kind"], "rectangular_through_hole");
    }
}

#[test]
fn coplanar_partitions_do_not_replace_real_hole_rims_or_outer_edges() {
    for slots in [1, 3, 4] {
        let r = plate(slots);
        let lines = r["scene"]["lines"].as_array().unwrap();
        assert!(lines.iter().all(|line| line["surface_partition"] != true));
        let steps = r["summary"]["steps"].as_array().unwrap();
        for (i, step) in steps.iter().enumerate() {
            assert_eq!(
                step["faces"],
                6 + 4 * (i + 1),
                "贯穿孔必须属于上下整面的内环"
            );
            assert_eq!(step["solids"], 1);
            assert_eq!(step["shells"], 1);
            assert_eq!(step["faces_with_holes"], 2);
            assert_eq!(step["inner_loops"], 2 * (i + 1));
            assert_eq!(step["coplanar_partition_edges"], 0);
        }
        for line in lines {
            let p: Vec<Point> = serde_json::from_value(line["points"].clone()).unwrap();
            if p.len() != 2
                || !(p.iter().all(|p| close(p[2], 0.)) || p.iter().all(|p| close(p[2], 0.02)))
            {
                continue;
            }
            let outer = [(0, 0.), (0, 0.8), (1, 0.), (1, 0.5)]
                .iter()
                .any(|&(axis, c)| p.iter().all(|p| close(p[axis], c)));
            let rim = holes(slots).into_iter().any(|(lo, hi)| {
                [lo, hi].iter().any(|&x| {
                    p.iter()
                        .all(|p| close(p[0], x) && (0.05 - 1e-5..=0.45 + 1e-5).contains(&p[1]))
                }) || [0.05, 0.45].iter().any(|&y| {
                    p.iter()
                        .all(|p| close(p[1], y) && (lo - 1e-5..=hi + 1e-5).contains(&p[0]))
                })
            });
            assert!(outer || rim, "聚面后不得留下平面内的分片线: {line}");
        }
    }
}
