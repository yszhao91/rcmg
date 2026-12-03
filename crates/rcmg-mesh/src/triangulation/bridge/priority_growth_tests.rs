//! 孔桥优先候选的独立规模/身份/取消合同；旧参考仅关闭同一正文的优化。
use super::*;
use crate::MetricBoundary;

type Vertex = PlanarPolygonVertex<usize>;

#[derive(Clone, Copy, Debug, Default)]
struct Work {
    units: usize,
    checkpoints: usize,
}

fn ring(points: impl IntoIterator<Item = [f64; 2]>, first: usize) -> Vec<Vertex> {
    points
        .into_iter()
        .enumerate()
        .map(|(index, point)| Vertex {
            point,
            payload: first + index,
        })
        .collect()
}

fn subdivided_square(count: usize) -> Vec<Vertex> {
    assert_eq!(count % 4, 0);
    let side = count / 4;
    // 所测边长/分段数为2的幂，坐标精确落在有限f32，不混三角函数误差。
    let step = 32.0 / side as f64;
    ring(
        (0..count).map(|index| {
            let at = (index % side) as f64 * step;
            match index / side {
                0 => [-16.0 + at, -16.0],
                1 => [16.0, -16.0 + at],
                2 => [16.0 - at, 16.0],
                _ => [-16.0, 16.0 - at],
            }
        }),
        0,
    )
}

fn run(outer: Vec<Vertex>, hole: &[Vertex], optimized: bool) -> (Vec<Vertex>, Work) {
    let mut work = Work::default();
    let result =
        bridge_for_test::<MetricBoundary, _, _>(outer, hole, &[], 1e-6, optimized, &mut |amount| {
            work.units += amount;
            work.checkpoints += 1;
            Ok::<(), ()>(())
        })
        .unwrap();
    (result, work)
}

fn area(vertices: &[Vertex]) -> f64 {
    vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .map(|(a, b)| a.point[0] * b.point[1] - a.point[1] * b.point[0])
        .sum::<f64>()
        * 0.5
}

#[test]
fn priority_bridge_work_growth_is_below_full_visibility_scan_growth() {
    let hole = ring([[6.0, -0.5], [6.0, 0.5], [7.0, 0.5], [7.0, -0.5]], 10_000);
    let mut previous: Option<(usize, Work, Work)> = None;
    for count in [32, 64, 128, 256] {
        let outer = subdivided_square(count);
        let (expected, old) = run(outer.clone(), &hole, false);
        let (actual, new) = run(outer, &hole, true);
        assert_eq!(
            actual, expected,
            "n={count}: 完整payload/occurrence次序不能改变"
        );
        assert_eq!(area(&actual), 32.0 * 32.0 - 1.0);
        assert_eq!(actual.len(), count + hole.len() + 2);
        assert!(new.units < old.units, "n={count}: {old:?} -> {new:?}");
        eprintln!(
            "bridge-work n={count} old_units={} new_units={} old_checkpoints={} new_checkpoints={}",
            old.units, new.units, old.checkpoints, new.checkpoints,
        );
        if let Some((prior_count, old_previous, new_previous)) = previous {
            let old_ratio = old.units as f64 / old_previous.units as f64;
            let new_ratio = new.units as f64 / new_previous.units as f64;
            eprintln!(
                "bridge-growth n={prior_count}->{count} old_ratio={old_ratio} new_ratio={new_ratio}",
            );
            // 固定4点孔下，原全可见性扫描为二次见证；新候选构建+一次可见性应近n log n。
            // 这是该族的工作账本回归，不是任意多孔输入的复杂度或墙钟承诺。
            assert!(old_ratio > 3.3, "全扫描规模见证失效：{old_ratio}");
            assert!(new_ratio < 2.9, "仍有近二次的工作增长：{new_ratio}");
        }
        previous = Some((count, old, new));
    }
}

#[test]
fn equal_coordinates_keep_distinct_material_wedge_occurrences() {
    // 方框已经拼入一个三角孔：(4,-4)有两个不同材料扇区，不得按坐标去重。
    // 新孔靠近该点，但原index=1的扇区不接受它，原index=6才接受。
    let outer = ring(
        [
            [-4.0, -4.0],
            [4.0, -4.0],
            [1.0, 0.0],
            [-1.0, -1.0],
            [-1.0, 1.0],
            [1.0, 0.0],
            [4.0, -4.0],
            [4.0, 4.0],
            [-4.0, 4.0],
        ],
        0,
    );
    let hole = ring(
        [[2.75, -2.25], [2.75, -1.75], [3.25, -1.75], [3.25, -2.25]],
        100,
    );
    let (expected, _) = run(outer.clone(), &hole, false);
    let (actual, _) = run(outer, &hole, true);
    assert_eq!(actual, expected);
    assert_eq!(
        actual.iter().filter(|vertex| vertex.payload == 1).count(),
        1
    );
    assert_eq!(
        actual.iter().filter(|vertex| vertex.payload == 6).count(),
        2
    );
    assert_eq!(area(&actual), 64.0 - 2.0 - 0.25);
}

#[test]
fn equal_distance_uses_current_index_not_payload_identity() {
    let outer = ring([[-4.0, -4.0], [4.0, -4.0], [4.0, 4.0], [-4.0, 4.0]], 0);
    let hole = ring([[-1.0, 1.0], [1.0, 0.0], [-1.0, -1.0]], 10);
    for rotation in 0..4 {
        let mut rotated = outer.clone();
        rotated.rotate_left(rotation);
        let expected_payload = rotated
            .iter()
            .find(|vertex| vertex.point[0] == 4.0)
            .unwrap()
            .payload;
        let (expected, _) = run(rotated.clone(), &hole, false);
        let (actual, _) = run(rotated, &hole, true);
        assert_eq!(actual, expected);
        assert_eq!(
            actual
                .iter()
                .filter(|vertex| vertex.payload == expected_payload)
                .count(),
            2
        );
    }
}

#[test]
fn prioritized_candidate_work_propagates_stops_without_continuing_callbacks() {
    let outer = subdivided_square(32);
    let hole = ring([[6.0, -0.5], [6.0, 0.5], [7.0, 0.5], [7.0, -0.5]], 100);
    let before = (outer.clone(), hole.clone());
    let (_, complete) = run(outer.clone(), &hole, true);
    for stop_at in [
        1,
        2,
        3,
        32,
        complete.units / 4,
        complete.units / 2,
        complete.units - 1,
    ] {
        let mut units = 0;
        let mut stopped = false;
        let result = bridge_for_test::<MetricBoundary, _, _>(
            outer.clone(),
            &hole,
            &[],
            1e-6,
            true,
            &mut |amount| {
                assert!(!stopped, "收到停止以后不允许继续请求工作");
                units += amount;
                if units >= stop_at {
                    stopped = true;
                    Err(stop_at)
                } else {
                    Ok(())
                }
            },
        );
        assert!(stopped, "停止注入未命中：{stop_at}");
        assert_eq!(result, Err(PolygonWorkError::Stopped(stop_at)));
        assert_eq!((outer.clone(), hole.clone()), before);
    }
}
