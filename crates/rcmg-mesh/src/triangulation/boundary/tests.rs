//! 独立给定f32离散边界合同；不将canonical面积164冒充真实交点面积165。
use crate::{
    CertifiedF32Boundary, PlanarPolygonVertex, PolygonTriangulationError as Error,
    PolygonTriangulationOptions, PolygonWorkError, triangulate_planar_polygon,
    triangulate_planar_polygon_with_boundary, triangulate_planar_polygon_with_work_and_boundary,
};
use alloc::collections::{BTreeMap, BTreeSet};
use alloc::vec::Vec;

type Vertex = PlanarPolygonVertex<usize>;
const OPTIONS: PolygonTriangulationOptions = PolygonTriangulationOptions {
    distance_tolerance: 1.0e-5,
};
const MICRO: [[u32; 2]; 3] = [[3046113277, 0], [880803796, 0], [3034578944, 3031433216]];

fn ring(points: &[[f64; 2]]) -> Vec<Vertex> {
    points
        .iter()
        .enumerate()
        .map(|(payload, &point)| Vertex { point, payload })
        .collect()
}
fn decode(bits: [u32; 2]) -> [f64; 2] {
    bits.map(|word| f64::from(f32::from_bits(word)))
}
fn strict(outer: &[Vertex], holes: &[Vec<Vertex>]) -> Result<Vec<[usize; 3]>, Error> {
    triangulate_planar_polygon_with_boundary::<CertifiedF32Boundary, _>(outer, holes, OPTIONS)
}
// 本夹具坐标均在2^-48格上，乘积和均小于i128范围；整数面积独立于生产Expansion。
fn lattice(point: [f64; 2]) -> [i128; 2] {
    point.map(|value| {
        let scaled = value * 281474976710656.0;
        let integer = scaled as i128;
        assert_eq!(integer as f64, scaled);
        assert_eq!(f64::from(value as f32), value);
        integer
    })
}
fn cross(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> i128 {
    let [a, b, c] = [a, b, c].map(lattice);
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn area2(ids: &[usize], points: &[[f64; 2]]) -> i128 {
    let origin = points[ids[0]];
    ids.windows(2)
        .skip(1)
        .map(|pair| cross(origin, points[pair[0]], points[pair[1]]))
        .sum()
}
fn triangles_area(points: &[[f64; 2]], triangles: &[[usize; 3]]) -> i128 {
    let mut seen = BTreeSet::new();
    let measured = triangles
        .iter()
        .map(|triangle| {
            assert!(triangle.iter().all(|&id| id < points.len()));
            seen.extend(triangle.iter().copied());
            let area = cross(
                points[triangle[0]],
                points[triangle[1]],
                points[triangle[2]],
            );
            assert!(area > 0, "零面积/反向三角不能作为材料覆盖");
            area
        })
        .sum();
    assert_eq!(seen, (0..points.len()).collect());
    measured
}

#[test]
fn actual_microtriangle_preserves_discrete_area_payload_and_default_metric() {
    let original = MICRO.map(decode);
    let expected = 253755205_i128 << 27; // canonical Fraction=253755205/2^70；非true RN165。
    assert_eq!(cross(original[0], original[1], original[2]).abs(), expected);
    assert_eq!(
        triangulate_planar_polygon(&ring(&original), &[], OPTIONS),
        Err(Error::DegenerateLoop)
    );
    for scale in [0.5, 1.0, 2.0] {
        for shift in [0.0, 1.0 / 16777216.0] {
            let points = original.map(|p| [p[0] * scale + shift, p[1] * scale - shift]);
            for reverse in [false, true] {
                let mut values = ring(&points);
                if reverse {
                    values.reverse();
                }
                let before = values.clone();
                let result = strict(&values, &[]).expect("原微三角有限f32非零边界必须可三角化");
                assert_eq!(result.len(), 1);
                assert_eq!(values, before);
                let want = if scale == 0.5 {
                    expected / 4
                } else if scale == 2.0 {
                    expected * 4
                } else {
                    expected
                };
                assert_eq!(triangles_area(&points, &result), want);
            }
        }
    }
}

fn oriented_edges(
    mut ids: Vec<usize>,
    positive: bool,
    points: &[[f64; 2]],
    out: &mut BTreeSet<(usize, usize)>,
) {
    if (area2(&ids, points) > 0) != positive {
        ids.reverse();
    }
    for (&a, &b) in ids.iter().zip(ids.iter().cycle().skip(1)).take(ids.len()) {
        out.insert((a, b));
    }
}
fn raw_cover(points: &[[f64; 2]], triangles: &[[usize; 3]], expected: i128) {
    assert_eq!(triangles.len(), 7);
    assert_eq!(triangles_area(points, triangles), expected);
    let mut edges = BTreeMap::new();
    for triangle in triangles {
        for index in 0..3 {
            *edges
                .entry((triangle[index], triangle[(index + 1) % 3]))
                .or_insert(0) += 1;
        }
    }
    let mut actual = BTreeSet::new();
    for (&(a, b), &count) in &edges {
        assert_eq!(count, 1);
        if !edges.contains_key(&(b, a)) {
            actual.insert((a, b));
        }
    }
    let mut outer = Vec::new();
    let mut touch = 0;
    for a in 0..5 {
        let b = (a + 1) % 5;
        outer.push(a);
        if cross(points[a], points[b], points[5]) == 0
            && points[5] != points[a]
            && points[5] != points[b]
            && (0..2).all(|axis| {
                points[5][axis] >= points[a][axis].min(points[b][axis])
                    && points[5][axis] <= points[a][axis].max(points[b][axis])
            })
        {
            outer.push(5);
            touch += 1;
        }
    }
    assert_eq!(touch, 1);
    let mut wanted = BTreeSet::new();
    oriented_edges(outer, true, points, &mut wanted);
    oriented_edges(alloc::vec![5, 6, 7], false, points, &mut wanted);
    assert_eq!(actual, wanted, "孔材料/原短边/孔尖payload不可丢失或冒领");
}
// 原Area observer四组真实pcurve采样bits；完整来源/SHA见manifest，未换canonical环。
#[rustfmt::skip]
const RAW: [[u32;16];4] = [
    [3204448260,3196059656,1056964608,3196059632,1056964600,3031433216,3036676096,3031433216,3204448260,3031433216,3034578944,3031433216,1048575984,3187671072,3196059616,3187671040],
    [1056964600,3031433216,1056964592,1048575984,3204448260,1048576000,3204448260,3031433216,3036676096,3031433216,3034578944,3031433216,3196059664,1040187360,1048576016,1040187408],
    [3204448260,3196059656,1056964608,3196059632,1056964600,3031433216,3032481792,3031433216,3204448260,3031433216,3034578944,3031433216,1048575984,3187671072,3196059616,3187671040],
    [1056964600,3031433216,1056964592,1048575984,3204448260,1048576000,3204448260,3031433216,3032481792,3031433216,3034578944,3031433216,3196059664,1040187360,1048576016,1040187408],
];

#[test]
fn actual_four_pcurve_holes_keep_exact_boundary_payload_and_material() {
    for (case, raw) in RAW.iter().enumerate() {
        let points: Vec<_> = raw.as_chunks::<2>().0.iter().copied().map(decode).collect();
        let values = ring(&points);
        let before = values.clone();
        let expected = if case % 2 == 0 {
            7696573267971_i128 << 52
        } else {
            61572661641189_i128 << 49
        };
        for reverse in [false, true] {
            let mut outer = values[..5].to_vec();
            let mut hole = values[5..].to_vec();
            if reverse {
                outer.reverse();
                hole.reverse();
            }
            let result = strict(&outer, &[hole]).expect("原真实raw pcurve孔必须通过认证f32入口");
            raw_cover(&points, &result, expected);
        }
        assert_eq!(values, before);
    }
}

#[test]
fn exact_zero_duplicates_unrepresented_and_nonfinite_are_explicit_errors() {
    let mut cases = alloc::vec![
        (
            alloc::vec![[0., 0.], [1., 0.], [2., 0.]],
            Error::DegenerateLoop
        ),
        (
            alloc::vec![[0., 0.], [0., 0.], [0., 1.]],
            Error::DegenerateLoop
        ),
        (
            alloc::vec![[0., 0.], [1., 0.], [0., 1.], [0., 0.]],
            Error::DegenerateLoop
        ),
    ];
    for value in [0.1, f64::MAX, f64::MIN_POSITIVE] {
        cases.push((
            alloc::vec![[0., 0.], [value, 0.], [0., 1.]],
            Error::NumericalFailure,
        ));
    }
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        cases.push((
            alloc::vec![[0., 0.], [value, 0.], [0., 1.]],
            Error::NonFiniteInput,
        ));
    }
    for (points, error) in cases {
        let source = ring(&points);
        let before: Vec<_> = source
            .iter()
            .map(|v| (v.point.map(f64::to_bits), v.payload))
            .collect();
        assert_eq!(strict(&source, &[]), Err(error));
        assert_eq!(
            source
                .iter()
                .map(|v| (v.point.map(f64::to_bits), v.payload))
                .collect::<Vec<_>>(),
            before
        );
    }
    // 默认Metric仍接收一般finite f64，不被新f32数据合同收窄。
    assert!(
        triangulate_planar_polygon(&ring(&[[0., 0.], [0.1, 0.], [0., 1.]]), &[], OPTIONS).is_ok()
    );
}

#[test]
fn certified_work_stops_once_without_retry_refund_or_source_mutation() {
    let points: Vec<_> = RAW[0]
        .as_chunks::<2>()
        .0
        .iter()
        .copied()
        .map(decode)
        .collect();
    let values = ring(&points);
    let holes = [values[5..].to_vec()];
    let before = values.clone();
    let mut ledger = Vec::new();
    let completed =
        triangulate_planar_polygon_with_work_and_boundary::<CertifiedF32Boundary, _, ()>(
            &values[..5],
            &holes,
            OPTIONS,
            &mut |amount| {
                ledger.push(amount);
                Ok(())
            },
        )
        .expect("原raw成功路径提供实际检查点序列");
    raw_cover(&points, &completed, 7696573267971_i128 << 52);
    assert!(!ledger.is_empty());
    for stop in 0..ledger.len() {
        let mut observed = Vec::new();
        let result = triangulate_planar_polygon_with_work_and_boundary::<
            CertifiedF32Boundary,
            _,
            usize,
        >(&values[..5], &holes, OPTIONS, &mut |amount| {
            observed.push(amount);
            if observed.len() == stop + 1 {
                Err(0x5a17)
            } else {
                Ok(())
            }
        });
        assert_eq!(result, Err(PolygonWorkError::Stopped(0x5a17)));
        assert_eq!(observed, ledger[..=stop]);
        assert_eq!(values, before);
        assert_eq!(holes[0], before[5..]);
    }
}
