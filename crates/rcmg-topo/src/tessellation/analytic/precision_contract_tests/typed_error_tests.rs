//! After专用：锁定两条精度耗尽的具体原因，并保留同深度宽容差成功控制。

use crate::SurfaceGeometry;
use crate::tessellation::{TessellationError, TessellationOptions, tessellate_curve};

use super::{QUARTER_TURN, rectangular_grid, surface};

#[test]
fn public_curve_reports_precision_limit_and_keeps_wide_tolerance_success() {
    let SurfaceGeometry::CurveExtrusion { profile, .. } = surface() else {
        panic!("原固定夹具必须为圆弧母线拉伸面");
    };
    let tight = tessellate_curve(
        &profile,
        (0.0, QUARTER_TURN),
        TessellationOptions {
            chord_tolerance: 1.0e-4,
            max_curve_depth: 1,
        },
    );
    assert_eq!(
        tight.expect_err("未满足几何误差的原曲线不能成功"),
        TessellationError::PrecisionLimit
    );
    let wide = tessellate_curve(
        &profile,
        (0.0, QUARTER_TURN),
        TessellationOptions {
            chord_tolerance: 0.1,
            max_curve_depth: 1,
        },
    )
    .expect("同原母线/同深度，满足宽容差必须成功");
    assert_eq!(wide.len(), 3);
}

#[test]
fn private_grid_reports_precision_limit_and_keeps_wide_tolerance_success() {
    let tight = rectangular_grid(
        &surface(),
        (0.0, QUARTER_TURN),
        (0.0, 1.0),
        TessellationOptions {
            chord_tolerance: 1.0e-4,
            max_curve_depth: 1,
        },
    );
    assert_eq!(
        tight.expect_err("未满足几何误差的原矩形网格不能成功"),
        TessellationError::PrecisionLimit
    );
    let wide = rectangular_grid(
        &surface(),
        (0.0, QUARTER_TURN),
        (0.0, 1.0),
        TessellationOptions {
            chord_tolerance: 0.1,
            max_curve_depth: 1,
        },
    )
    .expect("同原曲面/同深度，满足宽容差必须成功");
    assert_eq!(wide.len(), 4);
}
