//! 桥广相的关键反例与端点许可；直接约束原桥策略，不复制其判断实现。
use super::{PolygonTriangulationError, bridge_conflicts_with_edge};

const TOLERANCE: f64 = 1.0e-10;

#[test]
fn bridge_broadphase_collinear_positive_overlap_is_not_shared_endpoint_only() {
    let cases = [
        ([[0.0, -3.0], [0.0, 1.0]], [[-0.0, -2.0], [0.0, -3.0]]),
        ([[-3.0, 0.0], [1.0, 0.0]], [[-2.0, -0.0], [-3.0, 0.0]]),
        ([[0.0, 0.0], [2.0, 0.0]], [[0.0, 0.0], [1.0, 0.0]]),
        ([[0.0, 0.0], [2.0, 0.0]], [[2.0, 0.0], [0.0, 0.0]]),
    ];
    for (bridge, edge) in cases {
        for bridge in [bridge, [bridge[1], bridge[0]]] {
            for edge in [edge, [edge[1], edge[0]]] {
                assert_eq!(
                    bridge_conflicts_with_edge(bridge[0], bridge[1], edge[0], edge[1], TOLERANCE),
                    Ok(true)
                );
            }
        }
    }
}

#[test]
fn bridge_broadphase_nonshared_cross_and_interior_t_point_are_conflicts() {
    // 两个AABB仅交于一点，也不能在没有共同端点时豁免十字交点。
    assert_eq!(
        bridge_conflicts_with_edge([-1.0, 0.0], [1.0, 0.0], [0.0, -1.0], [0.0, 1.0], TOLERANCE),
        Ok(true)
    );
    // 现有边端点位于桥内部；不是允许的桥端点接触。
    assert_eq!(
        bridge_conflicts_with_edge(
            [0.0, -3.0],
            [0.0, 1.0],
            [-0.0, -2.0],
            [2.0, -2.0],
            TOLERANCE
        ),
        Ok(true)
    );
}

#[test]
fn bridge_broadphase_exact_common_endpoint_or_strict_separation_are_allowed() {
    for edge in [[[0.0, 0.0], [-1.0, 1.0]], [[1.0, 1.0], [2.0, 2.0]]] {
        assert_eq!(
            bridge_conflicts_with_edge([0.0, 0.0], [1.0, 1.0], edge[0], edge[1], TOLERANCE),
            Ok(false)
        );
    }
    // bbox交集是一条水平段，但桥在y轴非恒定，因此实际只在共同端点相交。
    assert_eq!(
        bridge_conflicts_with_edge([3.0, 1.0], [4.0, 0.0], [0.0, 0.0], [4.0, 0.0], TOLERANCE),
        Ok(false)
    );
    assert_eq!(
        bridge_conflicts_with_edge([0.0, 0.0], [1.0, 0.0], [3.0, -1.0], [3.0, 1.0], TOLERANCE),
        Ok(false)
    );
}

#[test]
fn bridge_broadphase_nan_and_infinity_keep_typed_error() {
    // 正常坐标本来严格分离，防止min/max把非法坐标藏成“不相交”。
    let base = [[-4.0, 0.0], [-3.0, 1.0], [3.0, 0.0], [4.0, 1.0]];
    for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        for vertex in 0..4 {
            for axis in 0..2 {
                let mut points = base;
                points[vertex][axis] = value;
                assert_eq!(
                    bridge_conflicts_with_edge(
                        points[0], points[1], points[2], points[3], TOLERANCE
                    ),
                    Err(PolygonTriangulationError::NonFiniteInput)
                );
            }
        }
    }
}
