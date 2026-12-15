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
