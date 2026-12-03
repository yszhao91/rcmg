//! 强制进入原恢复helper，逐检查点验证递归停止不落入几何Err重试。
use super::{PlanarPolygonVertex, PolygonWorkError, split_and_clip};
use alloc::{vec, vec::Vec};

#[derive(Debug, PartialEq, Eq)]
struct Stop(usize);

#[test]
fn polygon_work_recovery_children_stop_at_every_checkpoint_without_retry_or_refund() {
    let vertices = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0], [0.0, 2.0]]
        .into_iter()
        .enumerate()
        .map(|(payload, point)| PlanarPolygonVertex { point, payload })
        .collect::<Vec<_>>();
    let polygon = [0, 1, 2, 3];
    let mut output = Vec::new();
    let mut checkpoints = 0;
    split_and_clip(&vertices, &polygon, &mut output, 0, &mut |_| {
        checkpoints += 1;
        Ok::<(), Stop>(())
    })
    .unwrap();
    assert_eq!(output, vec![[0, 1, 2], [2, 3, 0]]);
    for stop_at in 0..checkpoints {
        let mut calls = 0;
        let mut charged = 0usize;
        let mut at_stop = 0;
        let mut output = Vec::new();
        let result = split_and_clip(&vertices, &polygon, &mut output, 0, &mut |amount| {
            let current = calls;
            calls += 1;
            if current == stop_at {
                at_stop = charged;
                Err(Stop(stop_at))
            } else {
                charged += amount;
                Ok(())
            }
        });
        assert_eq!(result, Err(PolygonWorkError::Stopped(Stop(stop_at))));
        assert_eq!(calls, stop_at + 1);
        assert_eq!(charged, at_stop);
    }
}
