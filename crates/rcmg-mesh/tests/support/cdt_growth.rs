//! 密集八孔夹具与独立解析面积、Euler和有向边关联oracle。
use rcmg_mesh::{
    PlanarConstrainedTriangle, PlanarConstraint, PlanarConstraintLimits, PlanarPolygonVertex,
    PolygonBoundaryTriangle,
};
use std::collections::BTreeMap;

pub(super) struct Fixture {
    pub points: Vec<[f64; 2]>,
    pub rings: Vec<Vec<PlanarPolygonVertex<usize>>>,
    pub constraints: Vec<PlanarConstraint<u32>>,
    area: f64,
}

impl Fixture {
    pub fn new(samples: usize) -> Self {
        let holes = [
            ([-30.0, 0.0], 13.0),
            ([30.0, 0.0], 17.5),
            ([-50.0, -40.0], 2.75),
            ([0.0, -48.0], 2.75),
            ([50.0, -40.0], 2.75),
            ([50.0, 40.0], 2.75),
            ([0.0, 48.0], 2.75),
            ([-50.0, 40.0], 2.75),
        ];
        let mut input = vec![vec![
            [-65.0, -55.0],
            [65.0, -55.0],
            [65.0, 55.0],
            [-65.0, 55.0],
        ]];
        let step = core::f64::consts::TAU / samples as f64;
        let mut radius_squared = 0.0;
        for ([x, y], radius) in holes {
            radius_squared += radius * radius;
            input.push(
                (0..samples)
                    .map(|i| {
                        let angle = -(i as f64) * step;
                        [x + radius * angle.cos(), y + radius * angle.sin()]
                    })
                    .collect(),
            );
        }
        let mut points = Vec::new();
        let mut constraints = Vec::new();
        let rings = input
            .into_iter()
            .map(|ring| {
                let first = points.len();
                let count = ring.len();
                ring.into_iter()
                    .enumerate()
                    .map(|(i, point)| {
                        let payload = points.len();
                        points.push(point);
                        constraints.push(PlanarConstraint {
                            vertices: [payload, first + (i + 1) % count],
                            regions: Some([Some(7), None]),
                        });
                        PlanarPolygonVertex { point, payload }
                    })
                    .collect()
            })
            .collect();
        Self {
            points,
            rings,
            constraints,
            // 独立正n边形解析面积；不是以被测三角化或另一三角化作为预期。
            area: 130.0 * 110.0 - 0.5 * samples as f64 * step.sin() * radius_squared,
        }
    }

    pub fn limits(&self) -> PlanarConstraintLimits {
        PlanarConstraintLimits {
            max_vertices: self.points.len(),
            max_constraints: self.constraints.len(),
            max_triangles: self.points.len() + 14,
        }
    }
}

fn key([a, b]: [usize; 2]) -> [usize; 2] {
    [a.min(b), a.max(b)]
}

pub(super) fn assert_geometry(f: &Fixture, triangles: &[[usize; 3]]) {
    assert_eq!(
        triangles.len(),
        f.points.len() + 2 * 8 - 2,
        "无Steiner点的Euler关系"
    );
    let mut used = vec![false; f.points.len()];
    let mut incidence = BTreeMap::<[usize; 2], Vec<[usize; 2]>>::new();
    let mut area = 0.0;
    for t in triangles {
        for &i in t {
            assert!(i < used.len(), "不能生成匿名点");
            used[i] = true;
        }
        let [a, b, c] = t.map(|i| f.points[i]);
        let twice = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        assert!(twice > 0.0);
        area += twice * 0.5;
        for i in 0..3 {
            let edge = [t[i], t[(i + 1) % 3]];
            incidence.entry(key(edge)).or_default().push(edge);
        }
    }
    assert!(
        (area - f.area).abs() < 1.0e-8,
        "area={area} expected={}",
        f.area
    );
    assert!(used.into_iter().all(|value| value), "所有原采样点须保留");
    for constraint in &f.constraints {
        assert_eq!(
            incidence.remove(&key(constraint.vertices)),
            Some(vec![constraint.vertices])
        );
    }
    for uses in incidence.values() {
        assert_eq!(uses.len(), 2, "非边界必须恰有两个材料侧");
        assert_eq!(uses[0], [uses[1][1], uses[1][0]]);
    }
}

pub(super) fn assert_polygon_sources(f: &Fixture, triangles: &[PolygonBoundaryTriangle<usize>]) {
    let mut original = BTreeMap::new();
    for (ring_index, ring) in f.rings.iter().enumerate() {
        for (segment, a) in ring.iter().enumerate() {
            let edge = [a.payload, ring[(segment + 1) % ring.len()].payload];
            original.insert(key(edge), (ring_index, segment, edge));
        }
    }
    for t in triangles {
        for side in 0..3 {
            let edge = [t.corners[(side + 1) % 3], t.corners[(side + 2) % 3]];
            match (original.get(&key(edge)), t.sides[side]) {
                (Some(&(ring, segment, expected)), Some(source)) => {
                    assert_eq!(
                        (source.ring, source.segment, source.reversed),
                        (ring, segment, false)
                    );
                    assert_eq!(edge, expected);
                }
                (None, None) => {}
                _ => panic!("边界来源丢失或内部对角冒充原边"),
            }
        }
    }
}

pub(super) fn assert_constraint_sources(
    constraints: &[PlanarConstraint<u32>],
    triangles: &[PlanarConstrainedTriangle<u32>],
) {
    let mut counts = vec![0; constraints.len()];
    for t in triangles {
        assert_eq!(t.region, 7);
        for side in 0..3 {
            let actual = [t.vertices[(side + 1) % 3], t.vertices[(side + 2) % 3]];
            for source in &t.sides[side] {
                let mut expected = constraints[source.constraint].vertices;
                if source.reversed {
                    expected.swap(0, 1);
                }
                assert_eq!(actual, expected);
                counts[source.constraint] += 1;
            }
        }
    }
    assert!(counts.into_iter().all(|n| n == 1));
}
