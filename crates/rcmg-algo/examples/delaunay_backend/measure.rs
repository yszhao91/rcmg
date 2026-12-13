//! 分开计时构建、导出和查询；独立穷举检查位于查询计时外。
use super::*;

pub(super) fn measure<L: HintGenerator<f64>>(
    source: &[Sample],
    family: &str,
    hint: &str,
    repeats: usize,
) -> Result<(), Box<dyn Error>> {
    // 来源lookup不能假定输入顺序就是作者ID；shuffle/重排序后仍校验原点。
    let mut by_id = vec![None; source.len()];
    for p in source {
        assert!(p.source < source.len() && by_id[p.source].replace(p).is_none());
    }
    for mode in [
        "bulk-stable",
        "bulk-fast",
        "incremental",
        "incremental-axis",
    ] {
        let mut build_ms = Vec::new();
        let mut export_ms = Vec::new();
        let mut query_ms = Vec::new();
        let mut move_restore8_ms = Vec::new();
        let mut checksum = 0usize;
        for _ in 0..repeats {
            let start = Instant::now();
            let mut t = match mode {
                "bulk-stable" => {
                    Dt::<L>::bulk_load_stable(source.to_vec()).map_err(|e| format!("{e:?}"))?
                }
                "bulk-fast" => Dt::<L>::bulk_load(source.to_vec()).map_err(|e| format!("{e:?}"))?,
                _ => {
                    let mut t = Dt::<L>::new();
                    let mut ordered = source.to_vec();
                    if mode == "incremental-axis" {
                        // 明确测试轴排序的成本，尚不是生产Auto策略；旋转/输入排列另测。
                        let (mut lo, mut hi) = (source[0].point_m, source[0].point_m);
                        for p in source {
                            lo.x = lo.x.min(p.point_m.x);
                            lo.y = lo.y.min(p.point_m.y);
                            hi.x = hi.x.max(p.point_m.x);
                            hi.y = hi.y.max(p.point_m.y);
                        }
                        let x_axis = hi.x - lo.x >= hi.y - lo.y;
                        ordered.sort_unstable_by(|a, b| {
                            let (a, b) = if x_axis {
                                ((a.point_m.x, a.point_m.y), (b.point_m.x, b.point_m.y))
                            } else {
                                ((a.point_m.y, a.point_m.x), (b.point_m.y, b.point_m.x))
                            };
                            a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1))
                        });
                    }
                    for p in ordered {
                        t.insert(p).map_err(|e| format!("{e:?}"))?;
                    }
                    t
                }
            };
            build_ms.push(start.elapsed().as_secs_f64() * 1000.);
            assert_eq!(t.num_vertices(), source.len());
            assert_eq!(
                t.num_vertices() + t.num_all_faces(),
                t.num_undirected_edges() + 2
            );
            let start = Instant::now();
            let mut seen = vec![false; source.len()];
            for p in t.vertices() {
                let record = p.data();
                assert!(!seen[record.source]);
                seen[record.source] = true;
                assert_eq!(record.point_m, by_id[record.source].unwrap().point_m);
            }
            assert!(seen.into_iter().all(|x| x));
            let triangles = t
                .inner_faces()
                .map(|f| f.vertices().map(|v| v.data().source))
                .collect::<Vec<_>>();
            black_box(&triangles);
            export_ms.push(start.elapsed().as_secs_f64() * 1000.);
            let queries = (0..128)
                .map(|i| {
                    let p = &source[(i * 7919) % source.len()].point_m;
                    Point2::new(p.x + 0.000321, p.y + 0.00037)
                })
                .collect::<Vec<_>>();
            let start = Instant::now();
            let nearest = queries
                .iter()
                .map(|q| t.nearest_neighbor(*q).unwrap().data().source)
                .collect::<Vec<_>>();
            query_ms.push(start.elapsed().as_secs_f64() * 1000.);
            checksum += nearest.iter().sum::<usize>();
            // 八次独立穷举oracle不计入查询计时；不能只让同一个后端自证。
            for (q, &id) in queries.iter().zip(&nearest).take(8) {
                let distance = |p: &Sample| {
                    let dx = p.point_m.x - q.x;
                    let dy = p.point_m.y - q.y;
                    dx * dx + dy * dy
                };
                let expected = source.iter().map(distance).fold(f64::INFINITY, f64::min);
                assert!(
                    (distance(by_id[id].unwrap()) - expected).abs() <= 1e-10 * expected.max(1.)
                );
            }
            let start = Instant::now();
            updates::move_and_restore(&mut t, source)?;
            move_restore8_ms.push(start.elapsed().as_secs_f64() * 1000.);
        }
        println!(
            "{{\"kind\":\"samples\",\"family\":{family:?},\"hint\":{hint:?},\"mode\":{mode:?},\"points\":{},\"build_ms\":{build_ms:?},\"export_ms\":{export_ms:?},\"nearest128_ms\":{query_ms:?},\"move_restore8_ms\":{move_restore8_ms:?},\"checksum\":{checksum},\"scope\":\"Fixed native release workload; input copy included; not RCMG wrapper overhead or production P99\"}}",
            source.len()
        );
    }
    Ok(())
}
