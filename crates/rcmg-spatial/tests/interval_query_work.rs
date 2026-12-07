//! 同一原区间树的计费/取消路径，按闭区间暴力oracle验证候选，不复制树。
use rcmg_scalar::Interval64;
use rcmg_spatial::IntervalTree;
#[test]
fn charged_query_matches_closed_interval_oracle_and_cancels() {
    let entries: Vec<_> = (0..100)
        .map(|id| {
            (
                id,
                Interval64::new((id % 17) as f64, (id % 17 + id % 5) as f64).unwrap(),
            )
        })
        .collect();
    let tree = IntervalTree::build(entries.clone()).unwrap();
    for q in [(-2., -1.), (0., 0.), (7.5, 8.5), (0., 30.)] {
        let query = Interval64::new(q.0, q.1).unwrap();
        let expected: Vec<_> = entries
            .iter()
            .filter_map(|(id, interval)| interval.intersection(query).is_some().then_some(id))
            .collect();
        let mut work = 0;
        let got = tree
            .query_interval_with(query, |n| {
                work += n;
                Ok::<_, ()>(())
            })
            .unwrap();
        assert_eq!(got, expected);
        assert_eq!(got, tree.query_interval(query));
        assert!(work > 0);
        let mut remaining = 0;
        assert_eq!(
            tree.query_interval_with(query, |n| {
                if remaining < n {
                    Err("cancelled")
                } else {
                    remaining -= n;
                    Ok(())
                }
            }),
            Err("cancelled")
        );
    }
}

#[test]
fn visitor_break_is_not_budget_failure_or_a_complete_result() {
    use core::ops::ControlFlow;
    let tree =
        IntervalTree::build((0..100).map(|id| (id, Interval64::new(0., 10.).unwrap()))).unwrap();
    let query = Interval64::point(5.).unwrap();
    let mut visited = Vec::new();
    let flow = tree
        .visit_interval_with(
            query,
            |_| Ok::<_, ()>(()),
            |id| {
                visited.push(*id);
                if visited.len() == 3 {
                    ControlFlow::Break(3)
                } else {
                    ControlFlow::Continue(())
                }
            },
        )
        .unwrap();
    assert_eq!(flow, ControlFlow::Break(3));
    assert_eq!(visited.len(), 3);
    let mut visits = 0;
    assert_eq!(
        tree.visit_interval_with(
            query,
            |_| Err("cancelled"),
            |_| {
                visits += 1;
                ControlFlow::<()>::Continue(())
            }
        ),
        Err("cancelled")
    );
    assert_eq!(visits, 0);
}

#[test]
fn right_hand_interval_queries_prune_sorted_upper_endpoints() {
    let tree =
        IntervalTree::build((1..=10_000).map(|id| (id, Interval64::new(0., id as f64).unwrap())))
            .unwrap();
    let mut work = 0;
    let result = tree
        .query_interval_with(Interval64::new(9999.5, 9999.75).unwrap(), |n| {
            work += n;
            Ok::<_, ()>(())
        })
        .unwrap();
    assert_eq!(result, vec![&10_000]);
    assert!(work <= 8, "不应为单个命中扫描整桶：{work}");
}
