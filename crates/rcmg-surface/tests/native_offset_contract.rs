//! 法向改用原生域后，原控制网偏移消费者仍须遵守同一参数合同。
use rcmg_core::XYZ;
use rcmg_surface::{NurbsSurface, operations::offset_surface};

fn plane() -> NurbsSurface {
    NurbsSurface::new_with_weights(
        vec![vec![XYZ::ZERO, XYZ::Y], vec![XYZ::X, XYZ::X + XYZ::Y]],
        vec![vec![2.0; 2]; 2],
        vec![2.0, 2.0, 5.0, 5.0],
        vec![10.0, 10.0, 14.0, 14.0],
        1,
        1,
    )
}

#[test]
fn native_parameter_plane_offset_keeps_finite_exact_translation() {
    let source = plane();
    for distance in [0.0, -0.5, 0.5] {
        let offset = offset_surface(&source, distance);
        assert_eq!(offset.u_knots, source.u_knots);
        assert_eq!(offset.v_knots, source.v_knots);
        assert_eq!(offset.weights, source.weights);
        for u in [2.0, 3.5, 5.0] {
            for v in [10.0, 12.0, 14.0] {
                let expected = XYZ::new((u - 2.0) / 3.0, (v - 10.0) / 4.0, distance);
                assert!((offset.evaluate(u, v) - expected).length() < 1e-6);
            }
        }
    }
}

#[test]
fn zero_offset_preserves_singular_control_net_without_querying_normal() {
    let mut source = plane();
    source
        .control_points
        .iter_mut()
        .flatten()
        .for_each(|p| *p = XYZ::X);
    let unchanged = offset_surface(&source, 0.0);
    assert_eq!(unchanged.control_points, source.control_points);
    assert_eq!(unchanged.weights, source.weights);
    assert_eq!(unchanged.u_knots, source.u_knots);
    assert_eq!(unchanged.v_knots, source.v_knots);
}
