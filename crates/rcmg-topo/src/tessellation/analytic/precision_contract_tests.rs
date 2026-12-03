//! 原解析矩形网格的非仿射精度耗尽合同；仅四个三角形的输入。

use super::{SurfaceGeometry, TessellationOptions, XYZ, rectangular_grid};
use crate::CurveGeometry;

const QUARTER_TURN: f32 = f32::from_bits(0x3fc9_0fdb);

fn surface() -> SurfaceGeometry {
    SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::Arc {
            center: XYZ::new(0.0, 0.0, 0.0),
            radius: 1.0,
            start_angle: 0.0,
            end_angle: QUARTER_TURN,
        },
        direction: XYZ::new(0.0, 0.0, 1.0),
    }
}

#[test]
fn rectangular_arc_extrusion_rejects_unmet_tolerance_at_step_limit() {
    let result = rectangular_grid(
        &surface(),
        (0.0, QUARTER_TURN),
        (0.0, 1.0),
        TessellationOptions {
            chord_tolerance: 1.0e-4,
            max_curve_depth: 1,
        },
    );
    assert!(
        result.is_err(),
        "圆弧母线不是整片仿射；两段弦高仍>0.076时不能因步数到限返回四三角: {result:?}"
    );
}

#[test]
fn rectangular_arc_extrusion_accepts_satisfied_tolerance_at_step_limit() {
    let triangles = rectangular_grid(
        &surface(),
        (0.0, QUARTER_TURN),
        (0.0, 1.0),
        TessellationOptions {
            chord_tolerance: 0.1,
            max_curve_depth: 1,
        },
    )
    .expect("同原曲面/同深度下满足误差的网格必须成功");
    assert_eq!(triangles.len(), 4);
    assert!(
        triangles
            .iter()
            .flatten()
            .all(|point| { point.x.is_finite() && point.y.is_finite() && point.z.is_finite() })
    );
}

#[path = "precision_contract_tests/typed_error_tests.rs"]
mod typed_error_tests;
