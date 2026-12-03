//! 张量积曲面原生重复端点；解析线性坐标与曲线共有节点核分别校验。
use rcmg_core::XYZ;
use rcmg_surface::{NurbsSurface, nurbs_differential::evaluate_nurbs_surface_jet};

#[test]
fn repeated_native_endpoints_select_nonzero_spans_in_both_surface_directions() {
    let cases = [
        (vec![-1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 2.0], 1.0),
        (vec![-1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 2.0], 0.0),
    ];
    for (u_knots, x0) in &cases {
        for (v_knots, y0) in &cases {
            let points = (0..4)
                .map(|i| (0..4).map(|j| XYZ::new(i as f32, j as f32, 0.0)).collect())
                .collect();
            let surface = NurbsSurface::new_with_weights(
                points,
                vec![vec![1.0; 4]; 4],
                u_knots.clone(),
                v_knots.clone(),
                2,
                2,
            );
            for u in [0.0_f32, 0.25, 0.75, 1.0] {
                for v in [0.0_f32, 0.25, 0.75, 1.0] {
                    let jet = evaluate_nurbs_surface_jet(&surface, u, v).unwrap();
                    assert_eq!(jet.point, XYZ::new(x0 + 2.0 * u, y0 + 2.0 * v, 0.0));
                    assert_eq!(jet.derivative_u, XYZ::new(2.0, 0.0, 0.0));
                    assert_eq!(jet.derivative_v, XYZ::new(0.0, 2.0, 0.0));
                    assert_eq!(jet.derivative_uu, XYZ::ZERO);
                    assert_eq!(jet.derivative_uv, XYZ::ZERO);
                    assert_eq!(jet.derivative_vv, XYZ::ZERO);
                    assert_eq!(jet.normal, XYZ::Z);
                }
            }
        }
    }
}
