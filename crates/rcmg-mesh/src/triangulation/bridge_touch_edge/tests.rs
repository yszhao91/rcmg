//! 独立原raw四环及exact T/受控工作合同；不改实际采样点、容差或payload身份。
use super::super::resolve;
use super::insert;
use crate::triangulation::{
    PlanarPolygonVertex as V, PolygonTriangulationError as Error, PolygonTriangulationOptions,
    PolygonWorkError, triangulate_planar_polygon,
};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    rc::Rc,
    vec::Vec,
};
use core::cell::Cell;
fn ring(points: &[[f64; 2]], offset: usize) -> Vec<V<usize>> {
    points
        .iter()
        .enumerate()
        .map(|(i, &point)| V {
            point,
            payload: offset + i,
        })
        .collect()
}
fn outer() -> Vec<V<usize>> {
    ring(&[[-2., -2.], [2., -2.], [2., 2.], [-2., 2.]], 0)
}
fn hole(y: f64) -> Vec<V<usize>> {
    ring(&[[0., y], [-0.5, -1.], [0.5, -1.]], 4)
}
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
#[test]
fn exact_t_inserts_original_hole_payload_without_removing_outer_rows() {
    let mut value = outer();
    let original = value.clone();
    let hole = hole(-2.);
    let (at, h) = resolve(&mut value, &hole, &mut |_| Ok::<_, ()>(()))
        .unwrap()
        .unwrap();
    assert_eq!(value.len(), original.len() + 1);
    assert_eq!(value[at], hole[h]);
    assert!(original.iter().all(|old| value.contains(old)));
}
#[test]
fn one_ulp_off_edge_is_not_welded_and_crossing_or_multiple_t_is_rejected() {
    for y in [(-2_f64).next_up(), (-2_f64).next_down()] {
        let mut value = outer();
        let original = value.clone();
        assert_eq!(
            resolve(&mut value, &hole(y), &mut |_| Ok::<_, ()>(())),
            Ok(None)
        );
        assert_eq!(value, original);
    }
    for points in [
        [[0., -2.], [-0.5, -3.], [0.5, -3.]],
        [[-2., 0.], [0., 1.], [2., 0.]],
    ] {
        assert_eq!(
            resolve(&mut outer(), &ring(&points, 4), &mut |_| Ok::<_, ()>(())),
            Err(PolygonWorkError::Geometry(Error::InvalidPolygon))
        );
    }
}
#[test]
fn resolve_stops_at_each_checkpoint_without_retry_or_refund() {
    let mut trace = Vec::new();
    assert!(
        resolve(&mut outer(), &hole(-2.), &mut |n| {
            trace.push(n);
            Ok::<_, usize>(())
        })
        .unwrap()
        .is_some()
    );
    for stop in 0..trace.len() {
        let mut calls = 0;
        let mut paid = 0;
        let mut value = outer();
        let result = resolve(&mut value, &hole(-2.), &mut |n| {
            assert_eq!(n, trace[calls]);
            let at = calls;
            calls += 1;
            if at == stop {
                Err(stop)
            } else {
                paid += n;
                Ok(())
            }
        });
        assert_eq!(result, Err(PolygonWorkError::Stopped(stop)));
        assert_eq!(calls, stop + 1);
        assert_eq!(paid, trace[..stop].iter().sum());
        // value是暂存工作副本；find阶段停止允许已有插入，不要求引入回滚事务。
        assert!(outer().iter().all(|old| value.contains(old)));
    }
}
struct Counted {
    id: usize,
    clones: Rc<Cell<usize>>,
}
impl Clone for Counted {
    fn clone(&self) -> Self {
        self.clones.set(self.clones.get() + 1);
        Self {
            id: self.id,
            clones: self.clones.clone(),
        }
    }
}
fn counted(spare: bool, clones: &Rc<Cell<usize>>) -> Vec<V<Counted>> {
    let mut value = outer()
        .into_iter()
        .map(|v| V {
            point: v.point,
            payload: Counted {
                id: v.payload,
                clones: clones.clone(),
            },
        })
        .collect::<Vec<_>>()
        .into_boxed_slice()
        .into_vec();
    if spare {
        value.reserve(4);
    }
    assert_eq!(value.len() == value.capacity(), !spare);
    value
}
#[test]
fn insert_grow_and_spare_capacity_charge_before_clone_or_move() {
    for spare in [false, true] {
        let clones = Rc::new(Cell::new(0));
        let point = V {
            point: [0., -2.],
            payload: Counted {
                id: 4,
                clones: clones.clone(),
            },
        };
        let mut trace = Vec::new();
        insert(&mut counted(spare, &clones), 1, &point, &mut |n| {
            trace.push(n);
            Ok::<_, usize>(())
        })
        .unwrap();
        assert_eq!(
            trace,
            if spare {
                alloc::vec![3, 1]
            } else {
                alloc::vec![4, 3, 1]
            }
        );
        assert_eq!(clones.get(), 1);
        for stop in 0..trace.len() {
            clones.set(0);
            let mut value = counted(spare, &clones);
            let mut calls = 0;
            let before = value
                .iter()
                .map(|v| (v.point, v.payload.id))
                .collect::<Vec<_>>();
            assert_eq!(
                insert(&mut value, 1, &point, &mut |n| {
                    assert_eq!(n, trace[calls]);
                    let at = calls;
                    calls += 1;
                    if at == stop { Err(stop) } else { Ok(()) }
                }),
                Err(PolygonWorkError::Stopped(stop))
            );
            assert_eq!(calls, stop + 1);
            assert_eq!(clones.get(), 0);
            assert_eq!(
                before,
                value
                    .iter()
                    .map(|v| (v.point, v.payload.id))
                    .collect::<Vec<_>>()
            );
        }
    }
}
fn area(ids: &[usize], points: &[[f64; 2]]) -> f64 {
    ids.iter()
        .zip(ids.iter().cycle().skip(1))
        .take(ids.len())
        .map(|(&a, &b)| points[a][0] * points[b][1] - points[a][1] * points[b][0])
        .sum::<f64>()
        * 0.5
}
fn boundary(
    mut ids: Vec<usize>,
    points: &[[f64; 2]],
    positive: bool,
    out: &mut BTreeSet<(usize, usize)>,
) {
    if (area(&ids, points) > 0.) != positive {
        ids.reverse();
    }
    for (&a, &b) in ids.iter().zip(ids.iter().cycle().skip(1)).take(ids.len()) {
        out.insert((a, b));
    }
}
fn assert_cover(points: &[[f64; 2]], triangles: &[[usize; 3]], expected: f64) {
    let mut seen = BTreeSet::new();
    let mut edges = BTreeMap::new();
    let mut measured = 0.;
    for t in triangles {
        let value = cross(points[t[0]], points[t[1]], points[t[2]]) * 0.5;
        assert!(value > 0.);
        measured += value;
        for i in 0..3 {
            assert!(t[i] < 8);
            seen.insert(t[i]);
            *edges.entry((t[i], t[(i + 1) % 3])).or_insert(0usize) += 1;
        }
    }
    assert_eq!(seen, (0..8).collect());
    assert!(
        (measured - expected).abs() < 1.0e-12,
        "{measured} != {expected}"
    );
    let mut actual = BTreeSet::new();
    for (&(a, b), &n) in &edges {
        assert_eq!(n, 1);
        if !edges.contains_key(&(b, a)) {
            actual.insert((a, b));
        }
    }
    // 只将现有孔顶5插到其真实外边内部；原near外点及2^-24短段必须仍在有向边界中。
    let mut outer = Vec::new();
    let mut touches = 0;
    for a in 0..5 {
        let b = (a + 1) % 5;
        outer.push(a);
        if cross(points[a], points[b], points[5]) == 0.
            && points[5] != points[a]
            && points[5] != points[b]
            && (0..2).all(|i| {
                points[5][i] >= points[a][i].min(points[b][i])
                    && points[5][i] <= points[a][i].max(points[b][i])
            })
        {
            outer.push(5);
            touches += 1;
        }
    }
    assert_eq!(touches, 1);
    let mut wanted = BTreeSet::new();
    boundary(outer, points, true, &mut wanted);
    boundary(alloc::vec![5, 6, 7], points, false, &mut wanted);
    assert_eq!(actual, wanted, "孔被填/短边丢失/边界方向或覆盖变化");
}
// RAW_CASES由area-r1/02-execute.log逐bits提取，见配套frozen-raw.json，不取canonical环。
#[rustfmt::skip]
const RAW_CASES: [([u32;16],u64,f64);4] = [
([3204448260,3196059656,1056964608,3196059632,1056964600,3031433216,3036676096,3031433216,3204448260,3031433216,3034578944,3031433216,1048575984,3187671072,3196059616,3187671040],4504438775332009411,7696573267971.0/35184372088832.0),
([1056964600,3031433216,1056964592,1048575984,3204448260,1048576000,3204448260,3031433216,3036676096,3031433216,3034578944,3031433216,3196059664,1040187360,1048576016,1040187408],4504438775332009411,61572661641189.0/281474976710656.0),
([3204448260,3196059656,1056964608,3196059632,1056964600,3031433216,3032481792,3031433216,3204448260,3031433216,3034578944,3031433216,1048575984,3187671072,3196059616,3187671040],4504438775332009411,7696573267971.0/35184372088832.0),
([1056964600,3031433216,1056964592,1048575984,3204448260,1048576000,3204448260,3031433216,3032481792,3031433216,3034578944,3031433216,3196059664,1040187360,1048576016,1040187408],4504438775332009411,61572661641189.0/281474976710656.0),
];
#[test]
fn actual_four_raw_pcurve_regions_preserve_material_boundary_and_payload_under_isometries() {
    for (raw, tolerance, expected) in RAW_CASES {
        let input: Vec<[f64; 2]> = raw
            .as_chunks::<2>()
            .0
            .iter()
            .map(|&[x, y]| [f64::from(f32::from_bits(x)), f64::from(f32::from_bits(y))])
            .collect();
        for transform in 0..3 {
            let points = input
                .iter()
                .map(|p| match transform {
                    0 => *p,
                    1 => [-p[1] + 16., p[0] - 8.],
                    _ => [-p[0] - 16., p[1] + 8.],
                })
                .collect::<Vec<_>>();
            let values = ring(&points, 0);
            let source = values.clone();
            let result = triangulate_planar_polygon(
                &values[..5],
                &[values[5..].to_vec()],
                PolygonTriangulationOptions {
                    distance_tolerance: f64::from_bits(tolerance),
                },
            )
            .expect("原pcurve采样四环必须成功，不能换canonical或offset");
            assert_eq!(values, source);
            assert_cover(&points, &result, expected);
        }
    }
}
