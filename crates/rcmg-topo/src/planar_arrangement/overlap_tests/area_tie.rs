//! 独立有理面积恰在f32中点，必须走完整来源oracle；uniqueRN矩形不能替代此门。
use super::*;

fn outline(width: f32) -> Vec<PlanarCurveInput<usize, Line>> {
    let up = f32::from_bits(width.to_bits() + 1);
    vec![
        input(10, [[0., 0.], [width, 0.]]),
        input(100, [[width, 0.], [up, 1.]]),
        input(110, [[up, 1.], [0., 1.]]),
        input(120, [[0., 1.], [0., 0.]]),
    ]
}
#[test]
fn contained_source_id_and_orientation_do_not_change_ties_to_even_material() {
    // 真面积(1+nextUp(1))/2=1+2^-24，RN-even为1；不以canonical点另算面积。
    for source in [1, 99] {
        for reverse in [false, true] {
            let mut rows = outline(1.);
            let mut points = [[0.25, 0.], [0.75, 0.]];
            if reverse {
                points.reverse();
            }
            rows.push(input(source, points));
            let graph = cache(rows).arrangement().clone();
            no_errors(&graph);
            assert_eq!(
                (graph.nodes.len(), graph.half_edges.len(), graph.faces.len()),
                (6, 12, 1)
            );
            assert_eq!(graph.faces[0].signed_area.to_bits(), 1_f32.to_bits());
            let mut ids = vec![source, 10, 100, 110, 120];
            ids.sort();
            assert_eq!(graph.faces[0].source_ids, ids);
        }
    }
}
#[test]
fn full_source_contains_two_overlapping_sources_independent_of_source_id_permutation() {
    // 真面积3+2^-23恰tie；不得先按ID删A，再留下互叠B/C无法唯一投影。
    for (a, b, c) in [(1, 10, 20), (30, 10, 20), (10, 1, 30)] {
        for reverse in [false, true] {
            let mut rows = outline(3.);
            rows[0].source_id = a;
            let mut bp = [[0., 0.], [2., 0.]];
            let mut cp = [[1., 0.], [3., 0.]];
            if reverse {
                bp.reverse();
                cp.reverse();
            }
            rows.extend([input(b, bp), input(c, cp)]);
            let graph = cache(rows).arrangement().clone();
            no_errors(&graph);
            assert_eq!(
                (graph.nodes.len(), graph.half_edges.len(), graph.faces.len()),
                (6, 12, 1)
            );
            assert_eq!(graph.faces[0].signed_area.to_bits(), 3_f32.to_bits());
            assert_eq!(
                graph
                    .shared_source_spans
                    .values()
                    .map(Vec::len)
                    .sum::<usize>(),
                7
            );
            let mut ids = vec![a, b, c, 100, 110, 120];
            ids.sort();
            assert_eq!(graph.faces[0].source_ids, ids);
        }
    }
}
#[test]
fn mutually_partial_sources_are_not_replaced_by_union_or_doubled_area() {
    // 物理[0,3]由A[0,2]与B[1,3]并集形成；双方都不包含对方，仍保守Uncertain。
    let mut rows = outline(3.);
    rows.remove(0);
    rows.extend([
        input(1, [[0., 0.], [2., 0.]]),
        input(2, [[1., 0.], [3., 0.]]),
    ]);
    let graph = cache(rows).arrangement().clone();
    rejected(&graph);
    assert!(graph.faces.is_empty());
}

#[test]
fn extended_partial_source_cannot_displace_complete_source_even_with_lower_id() {
    for source in [1, 99] {
        for reverse in [false, true] {
            let mut rows = outline(1.);
            let mut points = [[-1., 0.], [2., 0.]];
            if reverse {
                points.reverse();
            }
            rows.push(input(source, points));
            let graph = cache(rows).arrangement().clone();
            no_errors(&graph);
            assert_eq!(
                (graph.nodes.len(), graph.half_edges.len(), graph.faces.len()),
                (6, 12, 1)
            );
            assert_eq!(graph.faces[0].signed_area.to_bits(), 1_f32.to_bits());
            let mut ids = vec![source, 10, 100, 110, 120];
            ids.sort();
            assert_eq!(graph.faces[0].source_ids, ids);
        }
    }
}
