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
    let mut area = 0.;
    for (left, right) in [(a, b), (b, c)] {
        if left[0] == right[0] {
            continue;
        }
        // 失败不转成零面积；公共f64积分器的非有限值会由下方显式拒绝。
        area += rcmg_calculus::gauss_legendre_5(
            |u| {
                area_scale(surface, [u, a[1]])
                    .map(|metric| metric * height(left, right, u))
                    .unwrap_or(f64::NAN)
            },
            left[0],
            right[0],
        );
    }
    area.is_finite()
        .then_some(area)
        .ok_or(Error::SurfaceEvaluation)
}
