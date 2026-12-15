//! 直接编辑原生尺寸约束。作者仅指定驱动值与种子，求解由 CAD 原核完成。
use super::{fixture::Fixture, runner::solve_fixture};
use crate::model::{Output, number};
use rcmg_cad::constraints::{AngleBranch, Constraint as C};
use rcmg_core::XYZ;
use serde_json::Value;

/// 固定两弦端，圆心从半圆构型出发，等半径和弓高共同确定最终位置。
pub fn sagitta(v: &Value) -> Result<Output, String> {
    let half = number(v, "chord_m", 0.6, 2.)? as f32 * 0.5;
    let sagitta_m = number(v, "sagitta_m", 0.25, 1.5)? as f32;
    let branch = match v["bulge"].as_str() {
        Some("up") => AngleBranch::Clockwise,
        Some("down") => AngleBranch::CounterClockwise,
        _ => return Err("弧凸向必须为 up 或 down".into()),
    };
    let mut f = Fixture::new();
    let start = f.point(-half, 0., 0., true);
    let end = f.point(half, 0., 0., true);
    let center = f.point(0., 0., 0., false);
    f.plane_lock(center);
    f.constraints.push(C::PointOnCirclePoints {
        point: end,
        center,
        rim: start,
    });
    f.primary(C::ArcSagittaPoints {
        center,
        start,
        end,
        sagitta_m,
        branch,
        plane_normal: XYZ::Z,
    });
    solve_fixture("ArcSagittaPoints", f, v)
}

/// 固定基准线 CD 的长度和方向，只让 AB 的右端水平移动。
pub fn relation(v: &Value) -> Result<Output, String> {
    let base = number(v, "base_m", 0.6, 1.5)? as f32;
    let ratio = number(v, "ratio", 0.5, 2.)? as f32;
    let offset_m = number(v, "offset_m", -0.25, 0.5)? as f32;
    let mut f = Fixture::new();
    let a = f.point(0., 0.65, 0., true);
    let b = f.point(base, 0.65, 0., false);
    let c = f.point(0., 0., 0., true);
    let d = f.point(base, 0., 0., true);
    f.plane_lock(b);
    f.constraints.push(C::HorizontalPoints {
        point_a: a,
        point_b: b,
    });
    f.primary(C::DistanceRelationPoints {
        entity_a: a,
        entity_b: b,
        entity_c: c,
        entity_d: d,
        ratio,
        offset_m,
    });
    solve_fixture("DistanceRelationPoints", f, v)
}

/// 对照两组三点角。保留右边射线长度和平面约束，仅允许它绕顶点转动。
pub fn equal_angle(v: &Value) -> Result<Output, String> {
    let theta = number(v, "reference_rad", 0.3, 2.5)? as f32;
    let mirror = v["mirror"].as_bool().ok_or("mirror must be boolean")?;
    let mut f = Fixture::new();
    let a0 = f.point(-0.5, 0., 0., true);
    let apex_a = f.point(-1.5, 0., 0., true);
    let a1 = f.point(theta.cos() - 1.5, theta.sin(), 0., true);
    let b0 = f.point(2.5, 0., 0., true);
    let apex_b = f.point(1.5, 0., 0., true);
    let seed = theta + 0.23;
    let b1 = f.point(
        1.5 + seed.cos(),
        if mirror { -seed.sin() } else { seed.sin() },
        0.,
        false,
    );
    f.plane_lock(b1);
    f.constraints.push(C::Distance {
        entity_a: apex_b,
        entity_b: b1,
        distance: 1.,
    });
    f.primary(C::EqualAnglePoints {
        a0,
        apex_a,
        a1,
        b0,
        apex_b,
        b1,
        branch_a: AngleBranch::CounterClockwise,
        branch_b: if mirror {
            AngleBranch::Clockwise
        } else {
            AngleBranch::CounterClockwise
        },
        plane_normal: XYZ::Z,
    });
    solve_fixture("EqualAnglePoints", f, v)
}

/// 让直段跟随圆弧的弧长。参考弧固定，直段两端对称移开或靠拢。
pub fn curve_relation(v: &Value) -> Result<Output, String> {
    use rcmg_curve::ParametricCurve;
    let radius = number(v, "radius_m", 0.5, 1.5)? as f32;
    let ratio = number(v, "ratio", 0.5, 2.)? as f32;
    let offset_m = number(v, "offset_m", -0.25, 0.5)? as f32;
    let mut f = Fixture::new();
    let curve_a = f.curve(
        ParametricCurve::Line {
            start: XYZ::new(-0.5, -0.35, 0.),
            end: XYZ::new(0.5, -0.35, 0.),
        },
        false,
    );
    let curve_b = f.curve(
        ParametricCurve::CircularArc {
            center: XYZ::ZERO,
            start: XYZ::new(radius, 0., 0.),
            end: XYZ::new(0., radius, 0.),
            normal: XYZ::Z,
            clockwise: false,
        },
        true,
    );
    // 单独约束长度仍会留下三维平移和两个旋转自由度。以固定中点和水平端点定位，
    // 只锁一端的 Z，另一端的 Z 已由中点方程确定。
    use rcmg_curve::CurveControl;
    let start = f.point(-0.5, -0.35, 0., false);
    let end = f.point(0.5, -0.35, 0., false);
    let point = f.point(0., -0.35, 0., true);
    for (control, point) in [(CurveControl::Start, start), (CurveControl::End, end)] {
        f.constraints.push(C::CurveControlPoint {
            curve: curve_a,
            control,
            point,
        });
    }
    f.constraints.push(C::MidpointPoints { point, start, end });
    f.constraints.push(C::HorizontalPoints {
        point_a: start,
        point_b: end,
    });
    f.plane_lock(start);
    f.primary(C::CurveLengthRelation {
        curve_a,
        curve_b,
        ratio,
        offset_m,
    });
    solve_fixture("CurveLengthRelation", f, v)
}
