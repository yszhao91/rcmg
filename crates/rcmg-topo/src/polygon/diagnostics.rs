//! 可手动运行的分阶段诊断；不进入公开API或默认测试计数。
use super::{atoms, boundary, selection, split, types::*};
use alloc::{vec, vec::Vec};
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
use std::time::Instant;

#[test]
#[ignore = "显式release阶段计时；不是持续性能验收"]
fn polygon_stage_cost() {
    let circle = |x: f64| {
        Polygon2::new(
            (0..4096)
                .map(|i| {
                    let t = i as f64 / 4096. * core::f64::consts::TAU;
                    XY::new(x + 10. * t.cos(), 10. * t.sin())
                })
                .collect(),
        )
    };
    let a = [circle(0.)];
    let b = [circle(7.)];
    for _ in 0..3 {
        let mut work = Work::new(
            PolygonOptions {
                max_work: 100_000_000,
                ..Default::default()
            },
            |_| true,
        )
        .unwrap();
        let mut edges = Vec::new();
        for (operand, rings) in [(0, &a), (1, &b)] {
            for (contour, ring) in rings.iter().enumerate() {
                for edge in 0..ring.vertices.len() {
                    let (p, q) = (
                        ring.vertices[edge],
                        ring.vertices[(edge + 1) % ring.vertices.len()],
                    );
                    edges.push(Edge {
                        a: p,
                        b: q,
                        source: PolygonEdgeSource {
                            operand,
                            contour,
                            edge,
                            parameters: [0., 1.],
                        },
                        cuts: vec![(0., p), (1., q)],
                    });
                }
            }
        }
        let start = Instant::now();
        let index = super::index::EdgeIndex::new(edges.iter().map(|e| (e.a, e.b))).unwrap();
        split::run(&mut edges, &index, &mut work).unwrap();
        let split_ms = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let (nodes, atoms) = atoms::build(&edges, &mut work).unwrap();
        let atoms_ms = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let selected = selection::select(
            &nodes,
            atoms,
            &edges,
            &index,
            crate::BooleanOp::Difference,
            &mut work,
        )
        .unwrap();
        let selection_ms = start.elapsed().as_secs_f64() * 1000.;
        let start = Instant::now();
        let result = boundary::assemble(&nodes, selected, &mut work).unwrap();
        let boundary_ms = start.elapsed().as_secs_f64() * 1000.;
        assert!((result.area_m2().unwrap() - 137.08667167430656).abs() < 1e-8);
        std::println!(
            "{{\"split_ms\":{split_ms},\"atoms_ms\":{atoms_ms},\"selection_ms\":{selection_ms},\"boundary_ms\":{boundary_ms}}}"
        );
    }
}
