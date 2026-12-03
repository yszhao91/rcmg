//! 独立整数/二进制面积及边关联 oracle；不调用被测几何谓词或域传播。
use crate::{PlanarPolygonVertex, PolygonBoundaryTriangle};
use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec,
    vec::Vec,
};

pub(super) type Vertex = PlanarPolygonVertex<usize>;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Fixture {
    pub outer: Vec<Vertex>,
    pub holes: Vec<Vec<Vertex>>,
    pub points: Vec<[f64; 2]>,
}

impl Fixture {
    pub fn new(outer: Vec<[f64; 2]>, holes: Vec<Vec<[f64; 2]>>) -> Self {
        let mut points = Vec::new();
        let mut tag = |ring: Vec<[f64; 2]>| {
            ring.into_iter()
                .map(|point| {
                    let payload = points.len();
                    points.push(point);
                    Vertex { point, payload }
                })
                .collect()
        };
        let outer = tag(outer);
        let holes = holes.into_iter().map(tag).collect();
        Self {
            outer,
            holes,
            points,
        }
    }
    pub fn rings(&self) -> impl Iterator<Item = &[Vertex]> {
        core::iter::once(self.outer.as_slice()).chain(self.holes.iter().map(Vec::as_slice))
    }
}

pub(super) fn hole_rectangle(center: [f64; 2], radius: f64) -> Vec<[f64; 2]> {
    let [x, y] = center;
    vec![
        [x - radius, y - radius],
        [x - radius, y + radius],
        [x + radius, y + radius],
        [x + radius, y - radius],
    ]
}

pub(super) fn eight_holes() -> Fixture {
    let holes = [
        ([-30.0, 0.0], 13.0),
        ([30.0, 0.0], 17.5),
        ([-50.0, -40.0], 2.75),
        ([0.0, -48.0], 2.75),
        ([50.0, -40.0], 2.75),
        ([50.0, 40.0], 2.75),
        ([0.0, 48.0], 2.75),
        ([-50.0, 40.0], 2.75),
    ]
    .into_iter()
    .map(|(center, radius)| hole_rectangle(center, radius))
    .collect();
    Fixture::new(
        vec![[-65.0, -55.0], [65.0, -55.0], [65.0, 55.0], [-65.0, 55.0]],
        holes,
    )
}

pub(super) fn one_hole() -> Fixture {
    Fixture::new(
        vec![[0.0, 0.0], [8.0, 0.0], [8.0, 8.0], [0.0, 8.0]],
        vec![hole_rectangle([4.0, 4.0], 1.0)],
    )
}

fn twice(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn signed_area(ring: &[Vertex]) -> f64 {
    ring.iter()
        .zip(ring.iter().cycle().skip(1))
        .map(|(a, b)| a.point[0] * b.point[1] - a.point[1] * b.point[0])
        .sum::<f64>()
        * 0.5
}

pub(super) fn assert_mesh(fixture: &Fixture, triangles: &[[usize; 3]], expected_area: f64) {
    let mut area = 0.0;
    let mut used = BTreeSet::new();
    let mut incidence = BTreeMap::<[usize; 2], Vec<[usize; 2]>>::new();
    for triangle in triangles {
        assert!(
            triangle.iter().all(|&id| id < fixture.points.len()),
            "不能产生匿名新点"
        );
        let p = triangle.map(|i| fixture.points[i]);
        let doubled = twice(p[0], p[1], p[2]);
        assert!(doubled > 0.0, "每个材料三角都须CCW且正面积");
        area += doubled * 0.5;
        used.extend(triangle);
        for index in 0..3 {
            let edge = [triangle[index], triangle[(index + 1) % 3]];
            incidence
                .entry([edge[0].min(edge[1]), edge[0].max(edge[1])])
                .or_default()
                .push(edge);
        }
        for hole in &fixture.holes {
            let center = [0, 1]
                .map(|axis| hole.iter().map(|v| v.point[axis]).sum::<f64>() / hole.len() as f64);
            assert!(
                !(twice(p[0], p[1], center) >= 0.0
                    && twice(p[1], p[2], center) >= 0.0
                    && twice(p[2], p[0], center) >= 0.0),
                "矩形孔中心不能被任何材料三角覆盖"
            );
        }
    }
    assert!((area - expected_area).abs() <= expected_area * 1e-12);
    assert_eq!(
        used.into_iter().copied().collect::<BTreeSet<_>>(),
        (0..fixture.points.len()).collect()
    );
    for (ring_id, ring) in fixture.rings().enumerate() {
        let keep = (signed_area(ring) > 0.0) == (ring_id == 0);
        for segment in 0..ring.len() {
            let mut edge = [
                ring[segment].payload,
                ring[(segment + 1) % ring.len()].payload,
            ];
            if !keep {
                edge.swap(0, 1);
            }
            let key = [edge[0].min(edge[1]), edge[0].max(edge[1])];
            assert_eq!(
                incidence.remove(&key),
                Some(vec![edge]),
                "原环{ring_id}段{segment}须恰好有一个正确方向的材料侧"
            );
        }
    }
    for (_, uses) in incidence {
        assert_eq!(uses.len(), 2, "非边界侧只能是双侧内部边");
        assert_eq!(uses[0], [uses[1][1], uses[1][0]], "内部两侧必须反向");
    }
}

pub(super) fn assert_provenance(fixture: &Fixture, triangles: &[PolygonBoundaryTriangle<usize>]) {
    let mut original = BTreeMap::new();
    let mut counts = BTreeMap::new();
    for (ring_id, ring) in fixture.rings().enumerate() {
        for segment in 0..ring.len() {
            let edge = [
                ring[segment].payload,
                ring[(segment + 1) % ring.len()].payload,
            ];
            original.insert(edge, (ring_id, segment, false));
            original.insert([edge[1], edge[0]], (ring_id, segment, true));
            counts.insert((ring_id, segment), 0);
        }
    }
    for triangle in triangles {
        for opposite in 0..3 {
            let edge = [
                triangle.corners[(opposite + 1) % 3],
                triangle.corners[(opposite + 2) % 3],
            ];
            match (original.get(&edge), triangle.sides[opposite]) {
                (None, None) => {}
                (Some(&(ring, segment, reversed)), Some(source)) => {
                    assert_eq!(
                        (source.ring, source.segment, source.reversed),
                        (ring, segment, reversed)
                    );
                    *counts.get_mut(&(ring, segment)).unwrap() += 1;
                }
                _ => panic!("边界来源缺失或内部对角被误标，原边={edge:?}"),
            }
        }
    }
    assert!(
        counts.values().all(|&count| count == 1),
        "所有原边界段必须完整保留一次"
    );
}
