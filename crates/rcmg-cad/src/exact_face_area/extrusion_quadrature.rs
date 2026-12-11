//! 固定母线拉伸的Jac仅依赖u；三角裁剪域沿v精确消元，复用公共Gauss积分。
use super::{ExactFaceAreaError as Error, SurfaceGeometry, area_scale};

pub(super) fn estimate(surface: &SurfaceGeometry, mut points: [[f64; 2]; 3]) -> Result<f64, Error> {
    points.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let [a, b, c] = points;
    let height = |left: [f64; 2], right: [f64; 2], u: f64| {
        let interpolate =
            |p: [f64; 2], q: [f64; 2]| p[1] + (q[1] - p[1]) * ((u - p[0]) / (q[0] - p[0]));
        (interpolate(a, c) - interpolate(left, right)).abs()
    };
    let mut area = 0_f64;
    for (left, right) in [(a, b), (b, c)] {
        if left[0] == right[0] {
            continue;
        }
        // 可失败回调立即停止；在原面积错误合同边界映射，不再传NaN哨兵。
        area += rcmg_calculus::integrate_fixed_with(
            |u| area_scale(surface, [u, a[1]]).map(|metric| metric * height(left, right, u)),
            left[0],
            right[0],
            rcmg_calculus::FixedRule::GaussLegendre5,
            5,
        )
        .map_err(|_| Error::SurfaceEvaluation)?;
    }
    area.is_finite()
        .then_some(area)
        .ok_or(Error::SurfaceEvaluation)
}
