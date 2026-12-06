//! 唯一双参数Newton精化；所有搜索初始候选先回到真实原生参数域。
use super::{CurveIntersection, ParametricCurve, clamp_domain};

pub(super) fn refine(
    a: &ParametricCurve,
    b: &ParametricCurve,
    mut ta: f32,
    mut tb: f32,
    tolerance: f32,
) -> Option<CurveIntersection> {
    // 宽相交搜索允许略微越端点；首次残差早收敛也必须遵守原生参数域。
    ta = clamp_domain(a, ta);
    tb = clamp_domain(b, tb);
    for _ in 0..20 {
        let jet_a = a.jet(ta);
        let jet_b = b.jet(tb);
        let residual = jet_a.point - jet_b.point;
        if residual.length() <= tolerance {
            break;
        }
        let determinant = jet_a.first.y * jet_b.first.x - jet_a.first.x * jet_b.first.y;
        if determinant.abs() <= 1.0e-10 {
            let gradient_a = residual.dot(jet_a.first);
            let gradient_b = -residual.dot(jet_b.first);
            ta -= gradient_a / jet_a.first.dot(jet_a.first).max(1.0e-10);
            tb -= gradient_b / jet_b.first.dot(jet_b.first).max(1.0e-10);
        } else {
            let delta_a = (residual.x * jet_b.first.y - residual.y * jet_b.first.x) / determinant;
            let delta_b = (jet_a.first.x * residual.y - jet_a.first.y * residual.x) / determinant;
            ta -= delta_a;
            tb -= delta_b;
        }
        ta = clamp_domain(a, ta);
        tb = clamp_domain(b, tb);
    }
    let jet_a = a.jet(ta);
    let jet_b = b.jet(tb);
    if (jet_a.point - jet_b.point).length() > tolerance * 2.0 {
        return None;
    }
    let cross = jet_a.first.x * jet_b.first.y - jet_a.first.y * jet_b.first.x;
    let scale = jet_a.first.length() * jet_b.first.length();
    Some(CurveIntersection {
        point: (jet_a.point + jet_b.point) * 0.5,
        parameter_a: ta,
        parameter_b: tb,
        tangent: cross.abs() <= scale * 1.0e-4,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcmg_core::XYZ;

    fn line(start: [f32; 2], end: [f32; 2]) -> ParametricCurve {
        ParametricCurve::Line {
            start: XYZ::new(start[0], start[1], 0.0),
            end: XYZ::new(end[0], end[1], 0.0),
        }
    }

    #[test]
    fn initial_near_endpoint_seed_is_clamped_before_early_convergence() {
        let horizontal = line([0.0, 0.0], [1.0, 0.0]);
        for (x, seed) in [(0.0, -5.0e-6), (1.0, 1.0 + 5.0e-6)] {
            let vertical = line([x, -1.0], [x, 1.0]);
            let hit = refine(&horizontal, &vertical, seed, 0.5, 1.0e-5).unwrap();
            assert_eq!(hit.parameter_a, x);
            assert_eq!(hit.parameter_b, 0.5);
            assert_eq!([hit.point.x, hit.point.y], [x, 0.0]);
            let swapped = refine(&vertical, &horizontal, 0.5, seed, 1.0e-5).unwrap();
            assert_eq!(swapped.parameter_a, 0.5);
            assert_eq!(swapped.parameter_b, x);
        }
    }

    #[test]
    fn extrapolated_extension_hit_outside_native_domain_is_rejected() {
        let horizontal = line([0.0, 0.0], [1.0, 0.0]);
        for x in [-2.0, 3.0] {
            let vertical = line([x, -1.0], [x, 1.0]);
            assert!(refine(&horizontal, &vertical, x, 0.5, 1.0e-5).is_none());
            assert!(refine(&vertical, &horizontal, 0.5, x, 1.0e-5).is_none());
        }
    }
}
