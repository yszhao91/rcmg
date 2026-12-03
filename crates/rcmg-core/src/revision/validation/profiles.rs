//! 同进程交替测量真实借用适配与旧有整图投影，避免跨进程负载差异掩盖成本。

// 测试计时依赖宿主std；不进入no_std生产库。
extern crate std;

use super::*;
use crate::{DirectedGraph, RevisionBranchId, RevisionMetadata};

#[test]
#[ignore = "显式对比回退适配的借用/投影成本，不作为App帧率验收"]
fn borrowed_cycle_and_owned_projection_same_process() {
    use self::std::{hint::black_box, println, time::Instant};

    for count in [1024, 4096] {
        let main = RevisionBranchId::new(1);
        let mut dag = RevisionDag::new(
            RevisionId::new(0),
            0_u32,
            RevisionMetadata::default(),
            main,
            "main",
        );
        for id in 1..count {
            dag.commit(
                main,
                RevisionId::new(id),
                id as u32,
                RevisionMetadata::default(),
            )
            .unwrap();
        }
        for round in 0..9 {
            let variants = if round % 2 == 0 {
                [false, true]
            } else {
                [true, false]
            };
            for borrowed in variants {
                let dag = black_box(&dag);
                let begin = Instant::now();
                let cyclic = if borrowed {
                    has_cycle(dag, true)
                } else {
                    // 冻结旧适配的图投影；仍调用同一公共核，没有测试专用Kahn。
                    let mut graph = DirectedGraph::new();
                    for (id, revision) in &dag.revisions {
                        graph.add_node(*id);
                        for parent in &revision.parents {
                            if dag.revisions.contains_key(parent) {
                                graph.add_edge(*parent, *id);
                            }
                        }
                    }
                    graph.try_topological_order().is_none()
                };
                let ms = begin.elapsed().as_secs_f64() * 1000.0;
                assert!(!black_box(cyclic));
                println!("CYCLE_CHECK nodes={count} borrowed={borrowed} round={round} ms={ms:.6}");
            }
        }
    }
}
