//! 解析长方体的材料域 oracle；独立验证体积与每个输出面的两侧占据。
use rcmg_algo::boolean::{BooleanEngine, Triangle};
use rcmg_core::XYZ;
use rcmg_topo::BooleanOp;
#[path = "boolean_material_contract/placement.rs"]
mod placement;
#[path = "boolean_material_contract/winding.rs"]
mod winding;

#[derive(Clone, Copy)]
struct BoxSolid {
    low: [f32; 3],
    high: [f32; 3],
}

impl BoxSolid {
    fn contains(self, point: XYZ<f32>) -> bool {
        [point.x, point.y, point.z]
            .into_iter()
            .enumerate()
            .all(|(axis, value)| value > self.low[axis] && value < self.high[axis])
    }

    fn triangles(self) -> Vec<Triangle> {
        let point = |x: usize, y: usize, z: usize| {
            XYZ::new(
                [self.low[0], self.high[0]][x],
                [self.low[1], self.high[1]][y],
                [self.low[2], self.high[2]][z],
            )
        };
        let mut result = Vec::new();
        // 各面四点从外侧观察逆时针，独立于被测BSP及拓扑重建。
        for [a, b, c, d] in [
            [
                point(0, 0, 0),
                point(0, 0, 1),
                point(0, 1, 1),
                point(0, 1, 0),
            ],
            [
                point(1, 0, 0),
                point(1, 1, 0),
                point(1, 1, 1),
                point(1, 0, 1),
            ],
            [
                point(0, 0, 0),
                point(1, 0, 0),
                point(1, 0, 1),
                point(0, 0, 1),
            ],
            [
                point(0, 1, 0),
                point(0, 1, 1),
                point(1, 1, 1),
                point(1, 1, 0),
            ],
            [
                point(0, 0, 0),
                point(0, 1, 0),
                point(1, 1, 0),
                point(1, 0, 0),
            ],
            [
                point(0, 0, 1),
                point(1, 0, 1),
                point(1, 1, 1),
                point(0, 1, 1),
            ],
        ] {
            result.extend([Triangle::new(a, b, c), Triangle::new(a, c, d)]);
        }
        result
    }
}

fn occupied(a: BoxSolid, b: BoxSolid, op: BooleanOp, point: XYZ<f32>) -> bool {
    match op {
        BooleanOp::Union => a.contains(point) || b.contains(point),
        BooleanOp::Intersection => a.contains(point) && b.contains(point),
        BooleanOp::Difference => a.contains(point) && !b.contains(point),
        BooleanOp::SymmetricDifference => a.contains(point) != b.contains(point),
    }
}

fn verify(a: BoxSolid, b: BoxSolid, op: BooleanOp, expected_volume: f64) {
    for (order, (left, right)) in [(a, b), (b, a)].into_iter().enumerate() {
        // Difference不是交换运算；交换检查只用于其它三个集合运算。
        if op == BooleanOp::Difference && order == 1 {
            continue;
        }
        let result = BooleanEngine::new(1e-6)
            .execute(left.triangles(), right.triangles(), op)
            .unwrap();
        let mut volume = 0.0_f64;
        for triangle in &result.triangles {
            let [u, v, w] = triangle.vertices;
            let wide = |p: XYZ<f32>| XYZ::new(f64::from(p.x), f64::from(p.y), f64::from(p.z));
            volume += wide(u).dot(wide(v).cross(wide(w))) / 6.0;
            let normal = (v - u).cross(w - u).normalize();
            let center = (u + v + w) / 3.0;
            assert!(
                occupied(left, right, op, center - normal * 1e-3),
                "{op:?}: inward side is empty, face={triangle:?}"
            );
            assert!(
                !occupied(left, right, op, center + normal * 1e-3),
                "{op:?}: outward side is occupied, face={triangle:?}"
            );
        }
        assert!(
            (volume - expected_volume).abs() < 2e-5,
            "{op:?}: volume={volume}, expected={expected_volume}"
        );
        if expected_volume == 0.0 {
            assert!(result.triangles.is_empty());
        }
        winding::verify(&result.triangles, |point| occupied(left, right, op, point));
    }
}

const A: BoxSolid = BoxSolid {
    low: [0.0; 3],
    high: [2.0; 3],
};

#[test]
fn nested_xor_keeps_reversed_cavity_boundary() {
    let outer = BoxSolid {
        low: [-2.0; 3],
        high: [2.0; 3],
    };
    let inner = BoxSolid {
        low: [-1.0; 3],
        high: [1.0; 3],
    };
    verify(outer, inner, BooleanOp::SymmetricDifference, 56.0);
}

#[test]
fn offset_overlap_checks_all_four_material_operations() {
    let b = BoxSolid {
        low: [1.0, 0.5, 0.25],
        high: [3.0, 2.5, 2.25],
    };
    for (op, volume) in [
        (BooleanOp::Union, 13.375),
        (BooleanOp::Intersection, 2.625),
        (BooleanOp::Difference, 5.375),
        (BooleanOp::SymmetricDifference, 10.75),
    ] {
        verify(A, b, op, volume);
    }
}

#[test]
fn disjoint_boxes_on_shared_support_planes_preserve_both_shells() {
    let b = BoxSolid {
        low: [3.0, 0.0, 0.0],
        high: [5.0, 2.0, 2.0],
    };
    verify(A, b, BooleanOp::Union, 16.0);
    verify(A, b, BooleanOp::SymmetricDifference, 16.0);
    verify(A, b, BooleanOp::Intersection, 0.0);
}

#[test]
fn overlapping_coplanar_faces_are_clipped_to_material_domain() {
    let b = BoxSolid {
        low: [1.0, 0.0, 0.0],
        high: [3.0, 2.0, 2.0],
    };
    for (op, volume) in [
        (BooleanOp::Union, 12.0),
        (BooleanOp::Intersection, 4.0),
        (BooleanOp::Difference, 4.0),
        (BooleanOp::SymmetricDifference, 8.0),
    ] {
        verify(A, b, op, volume);
    }
}

#[test]
fn touching_xor_has_no_internal_shared_face() {
    let b = BoxSolid {
        low: [2.0, 0.0, 0.0],
        high: [4.0, 2.0, 2.0],
    };
    verify(A, b, BooleanOp::SymmetricDifference, 16.0);
}

#[test]
fn identical_xor_is_empty() {
    verify(A, A, BooleanOp::SymmetricDifference, 0.0);
}
