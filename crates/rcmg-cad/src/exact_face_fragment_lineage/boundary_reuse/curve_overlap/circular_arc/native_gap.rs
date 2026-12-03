//! 同原生圆系数的严格物理预算映射；原Arc证书加Interval64向外界，不扩有效容差。
use super::certify_circular_arc_overlap;
use rcmg_scalar::Interval64;
use rcmg_topo::CurveGeometry;

/// 两个非零子域须来自同一实数系数圆；不跨原f32 TAU的rem_euclid断点。
/// 调用者另证实际旧Edge子域/Loop/Vertex身份；本层只证整段参数映射的物理距离。
pub(crate) fn certify_native_gap_mapping(
    source: &CurveGeometry,
    gap: (f32, f32),
    boundary: &CurveGeometry,
    target: (f32, f32),
    tolerance: f32,
) -> bool {
    if !tolerance.is_finite() || tolerance <= 0. || !interior(gap) || !interior(target) {
        return false;
    }
    let (
        CurveGeometry::CircularArc {
            center: a,
            normal: an,
            reference_direction: ax,
            radius: ar,
            ..
        },
        CurveGeometry::CircularArc {
            center: b,
            normal: bn,
            reference_direction: bx,
            radius: br,
            ..
        },
    ) = (source, boundary)
    else {
        return false;
    };
    if (a, an, ax, ar) != (b, bn, bx, br) {
        return false;
    }
    let Ok(certificate) = certify_circular_arc_overlap(source, gap, boundary, target, tolerance)
    else {
        return false;
    };
    // 原证书的effective roundoff预算不能单独授予本片更严格的原物理预算。
    // 同系数已保证实际圆框相同；旧atan2自点积的非零舍入相位不改变下方独立整段界。
    if certificate.reversed || certificate.maximum_error_bound > tolerance {
        return false;
    }
    let Some((x, y)) = rcmg_topo::tessellation::try_circular_arc_axes(*an, *ax) else {
        return false;
    };
    let point = |v: f32| Interval64::point(f64::from(v)).ok();
    let Some((first, last, radius, limit)) = point(target.0)
        .zip(point(gap.0))
        .zip(point(target.1).zip(point(gap.1)))
        .zip(point(*ar).zip(point(tolerance)))
        .map(|((a, b), (r, t))| (a.0 - a.1, b.0 - b.1, r, t))
    else {
        return false;
    };
    let Ok(phase) = Interval64::new(
        first.lower().min(last.lower()),
        first.upper().max(last.upper()),
    ) else {
        return false;
    };
    let mut norm_squared = Interval64::point(0.).expect("有限常量");
    for component in [x.x, x.y, x.z, y.x, y.y, y.z] {
        let Some(value) = point(component) else {
            return false;
        };
        norm_squared = norm_squared + value.square();
    }
    // 原Frobenius界仍有效。对G=AᵀA再用最大绝对行和界λmax，
    // 全程Interval64向外包围；同单位XY框得到1，不能因松界2误拒原顶点预算。
    let zero = Interval64::point(0.).expect("有限常量");
    let (mut xx, mut xy, mut yy) = (zero, zero, zero);
    for (a, b) in [(x.x, y.x), (x.y, y.y), (x.z, y.z)] {
        let Some((a, b)) = point(a).zip(point(b)) else {
            return false;
        };
        xx = xx + a.square();
        xy = xy + a * b;
        yy = yy + b.square();
    }
    let Ok(cross) = Interval64::point(xy.lower().abs().max(xy.upper().abs())) else {
        return false;
    };
    let upper = (xx + cross).upper().max((yy + cross).upper());
    let Ok(norm_squared) = Interval64::new(0., norm_squared.upper().min(upper)) else {
        return false;
    };
    // 共同中心严格抵消，整段弦长<=原轴矩阵operator界*r*|参数差|。
    // 仿射参数差最大值在两端；取两个已证上界之小者，不扩大任何容差。
    let squared_error = radius.square() * phase.square() * norm_squared;
    let threshold = limit.square();
    squared_error.upper().is_finite()
        && threshold.lower().is_finite()
        && squared_error.upper() <= threshold.lower()
}

fn interior(range: (f32, f32)) -> bool {
    range.0.is_finite()
        && range.1.is_finite()
        && 0. <= range.0
        && range.0 < range.1
        && range.1 < core::f32::consts::TAU
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcmg_core::XYZ;

    fn circle(radius: f32) -> CurveGeometry {
        CurveGeometry::CircularArc {
            center: XYZ::new(4., 0., 1.25),
            normal: XYZ::new(0., 0., 1.),
            reference_direction: XYZ::new(1., 0., 0.),
            radius,
            start_angle: 0.,
            end_angle: core::f32::consts::TAU,
        }
    }

    #[test]
    fn true_native_gap_maps_only_to_actual_nondegenerate_old_subdomain_at_original_length_budget() {
        let p = f32::from_bits(0x40490fda);
        let pi = f32::from_bits(0x40490fdb);
        let start = f32::from_bits(0x40490fd9);
        assert!(certify_native_gap_mapping(
            &circle(1.),
            (p, pi),
            &circle(1.),
            (start, p),
            1e-5
        ));
        assert!(!certify_native_gap_mapping(
            &circle(1.),
            (p, pi),
            &circle(1.),
            (start, p),
            1e-8
        ));
        assert!(!certify_native_gap_mapping(
            &circle(4096.),
            (p, pi),
            &circle(4096.),
            (start, p),
            1e-5
        ));
        assert!(!certify_native_gap_mapping(
            &circle(1.),
            (p, pi),
            &circle(1.),
            (p, p),
            1e-5
        ));
    }

    #[test]
    fn unknown_period_crossing_and_distinct_supports_never_receive_gap_certificate() {
        let c = circle(1.);
        assert!(!certify_native_gap_mapping(
            &c,
            (0., 1e-7),
            &c,
            (f32::from_bits(0x40c8_f5c3), core::f32::consts::TAU),
            1e-5
        ));
        assert!(!certify_native_gap_mapping(
            &c,
            (core::f32::consts::TAU - 1e-7, core::f32::consts::TAU),
            &c,
            (0., 1e-7),
            1e-5
        ));
        assert!(!certify_native_gap_mapping(
            &c,
            (1., 1.000001),
            &circle(2.),
            (1., 1.000001),
            1e-5
        ));
        assert!(!certify_native_gap_mapping(
            &c,
            (1., 1.000001),
            &c,
            (1., 1.000001),
            f32::NAN
        ));
    }

    #[test]
    fn actual_step3_three_ulp_gap_respects_original_extruded_vertex_budget() {
        // 真实97ba cap第2/3弧接缝；新tool的BRepVertex默认预算为1e-6。
        let p = f32::from_bits(0x40490fd8);
        let next = f32::from_bits(0x40490fdb);
        let suffix = (f32::from_bits(0x40490fd5), p);
        let mut curve = circle(1.);
        let CurveGeometry::CircularArc { center, .. } = &mut curve else {
            unreachable!()
        };
        center.z = 1.5;
        assert!(certify_native_gap_mapping(
            &curve,
            (p, next),
            &curve,
            suffix,
            1e-6
        ));
        assert!(!certify_native_gap_mapping(
            &curve,
            (p, next),
            &curve,
            suffix,
            1e-7
        ));
        // 相同角缺口在更大半径下仍不得借新界超出同一原预算。
        assert!(!certify_native_gap_mapping(
            &circle(2.),
            (p, next),
            &circle(2.),
            suffix,
            1e-6
        ));
    }

    #[test]
    fn identical_noncardinal_frames_keep_whole_gap_proof_despite_rounded_self_phase() {
        let p = f32::from_bits(0x40490fda);
        let pi = f32::from_bits(0x40490fdb);
        let suffix = (f32::from_bits(0x40490fd9), p);
        for normal in [XYZ::new(1., 2., 3.), XYZ::new(-1., -2., -3.)] {
            let mut curve = circle(1.);
            let CurveGeometry::CircularArc {
                normal: stored_normal,
                reference_direction,
                ..
            } = &mut curve
            else {
                unreachable!()
            };
            *stored_normal = normal;
            *reference_direction = XYZ::new(1., 1., -1.);
            let certificate =
                certify_circular_arc_overlap(&curve, (p, pi), &curve, suffix, 1e-5).unwrap();
            // 此有限夹具明确区分被移除的phase==0限制；物理预算仍由原证书与Interval双证。
            assert_ne!(certificate.phase, 0.);
            assert!(!certificate.reversed);
            assert!(certify_native_gap_mapping(
                &curve,
                (p, pi),
                &curve,
                suffix,
                1e-5
            ));
        }
    }
}
