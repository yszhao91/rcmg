//! 有界圆弧拉伸面的四边修剪。两条圆弧有独立的原生 u 端点，不能用外接矩形替代。
use super::{
    SurfaceGeometry, TessellationError, TessellationOptions, XYZ, interpolate, offset,
    push_triangle, required_steps,
};
use crate::CurveGeometry;
use alloc::vec::Vec;

type Triangles = Vec<[XYZ<f32>; 3]>;

/// 仅接收两条等高弧和两条近轴向边，且四角保持同一绕向。
/// 弧参数为 rad，拉伸参数无量纲，弦差为 m。原始拓扑与 p-curve 不变。
pub(super) fn tessellate(
    surface: &SurfaceGeometry,
    points: &[[f32; 2]],
    options: TessellationOptions,
) -> Result<Option<Triangles>, TessellationError> {
    let SurfaceGeometry::CurveExtrusion {
        profile: CurveGeometry::CircularArc { radius, .. } | CurveGeometry::Arc { radius, .. },
        ..
    } = surface
    else {
        return Ok(None);
    };
    let [a, b, c, d] = points else {
        return Ok(None);
    };
    let (a, b, c, d) = if a[1] == b[1] {
        (a, b, c, d)
    } else {
        (b, c, d, a)
    };
    if a[1] != b[1]
        || c[1] != d[1]
        || a[1] == c[1]
        || a[0] == b[0]
        || c[0] == d[0]
        || (a[0] < b[0]) != (d[0] < c[0])
    {
        return Ok(None);
    }
    let ordered = |x: f32, y: f32| (x.min(y), x.max(y));
    let first = ordered(a[0], b[0]);
    let second = ordered(c[0], d[0]);
    let (lo, hi) = if a[1] < c[1] {
        (first, second)
    } else {
        (second, first)
    };
    let heights = ordered(a[1], c[1]);
    let skew = (lo.0 - hi.0).abs().max((lo.1 - hi.1).abs());
    // 真矩形继续使用原母线；斜切产生的长侧向跨度需要更一般的曲面细分。
    if skew == 0. || skew * radius.abs() > options.chord_tolerance * 0.5 {
        return Ok(None);
    }
    let width = (lo.1 - lo.0).max(hi.1 - hi.0);
    let mut steps = required_steps(
        surface,
        if lo.1 - lo.0 >= hi.1 - hi.0 { lo } else { hi },
        heights,
        true,
        options,
    )?;
    // 拉伸项仿射。弧的二阶导范数为半径，三角形内的最大 u 跨度还要包含两段错位。
    while {
        let du = f64::from(width) / steps as f64 + f64::from(skew);
        f64::from(radius.abs()) * du * du > 8. * f64::from(options.chord_tolerance)
    } {
        if steps >= 1usize << options.max_curve_depth.min(12) {
            return Err(TessellationError::PrecisionLimit);
        }
        steps *= 2;
    }
    let column = |i| -> Result<_, TessellationError> {
        let u = |r: (f32, f32)| {
            if i == steps {
                r.1
            } else {
                interpolate(r, i, steps)
            }
        };
        Ok([
            offset::surface_point(surface, [u(lo), heights.0])?,
            offset::surface_point(surface, [u(hi), heights.1])?,
        ])
    };
    let mut output = Vec::with_capacity(2 * steps);
    let mut left = column(0)?;
    for i in 1..=steps {
        let right = column(i)?;
        push_triangle(&mut output, [left[0], right[0], right[1]]);
        push_triangle(&mut output, [left[0], right[1], left[1]]);
        left = right;
    }
    Ok(Some(output))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn trimmed_arc_keeps_both_rows_and_curvature() {
        let surface = SurfaceGeometry::CurveExtrusion {
            profile: CurveGeometry::CircularArc {
                center: XYZ::new(-0.27, 0., -0.12),
                radius: 0.14,
                normal: XYZ::Z,
                reference_direction: -XYZ::X,
                start_angle: 0.,
                end_angle: core::f32::consts::FRAC_PI_2,
            },
            direction: XYZ::Z * 0.56,
        };
        let mut corners = [
            [1.5707946, 0.2142857],
            [8.742276e-8, 0.2142857],
            [0., 0.],
            [core::f32::consts::FRAC_PI_2, 0.],
        ];
        let options = TessellationOptions {
            chord_tolerance: 1e-4,
            max_curve_depth: 16,
        };
        for _ in 0..2 {
            let triangles = tessellate(&surface, &corners, options).unwrap().unwrap();
            for uv in corners {
                let p = offset::surface_point(&surface, uv).unwrap();
                assert!(triangles.iter().flatten().any(|q| *q == p));
            }
            let area: f32 = triangles
                .iter()
                .map(|[a, b, c]| (*b - *a).cross(*c - *a).length() * 0.5)
                .sum();
            assert!((area - 0.14 * core::f32::consts::FRAC_PI_2 * 0.12).abs() < 1e-5);
            corners.reverse();
        }
        corners[0][0] += 0.1;
        assert!(tessellate(&surface, &corners, options).unwrap().is_none());
    }
}
