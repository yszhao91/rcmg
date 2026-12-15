//! 已知弦长、弓高和朝向，用等距方程求圆心，再对有向有限弧作空间投影。
use super::{fixture::Fixture, runner::solve_fixture};
use crate::model::{Output, number};
use rcmg_cad::constraints::Constraint as C;
use serde_json::Value;

pub fn run(v: &Value) -> Result<Output, String> {
    let half = 0.5 * number(v, "chord_m", 0.6, 2.)? as f32;
    let rise = number(v, "sagitta_m", 0.25, 1.5)? as f32;
    let up = match v["bulge"].as_str() {
        Some("up") => true,
        Some("down") => false,
        _ => return Err("Expected bulge up or down".into()),
    };
    let mut f = Fixture::new();
    let left = f.point(-half, 0., 0., true);
    let right = f.point(half, 0., 0., true);
    let apex = f.point(0., if up { rise } else { -rise }, 0., true);
    let center = f.point(0., 0., 0., false);
    f.plane_lock(center);
    for p in [right, apex] {
        f.constraints.push(C::EqualDistance {
            entity_a: center,
            entity_b: left,
            entity_c: center,
            entity_d: p,
        });
    }
    // 首帧只显示已知尺寸和待求圆心，收敛后再组装圆弧。
    let mut output = solve_fixture("ChordSagitta", f, v)?;
    for frame in &mut output.frames {
        frame.scene.lines.push(crate::model::line(
            vec![[-half as f64, 0., 0.], [half as f64, 0., 0.]],
            "#64748b",
        ));
        frame.scene.lines.push(crate::model::line(
            vec![
                [0., 0., 0.],
                [0., if up { rise as f64 } else { -rise as f64 }, 0.],
            ],
            "#64748b",
        ));
    }
    output.scene = output.frames[1].scene.clone();
    Ok(output)
}

pub(super) fn append(
    scene: &mut crate::model::Scene,
    summary: &mut Value,
    entities: &[rcmg_cad::constraints::GeometricEntity],
    v: &Value,
) -> Result<(), String> {
    use crate::model::{Label, line, xyz};
    use rcmg_cad::constraints::GeometricEntity::Point;
    use rcmg_core::XYZ;
    use rcmg_curve::ParametricCurve;
    use serde_json::json;
    let query = XYZ::new(
        number(v, "probe_x_m", -1.5, 1.5)? as f32,
        number(v, "probe_y_m", -1.5, 1.5)? as f32,
        0.,
    );
    if summary["converged"] != true {
        return Ok(());
    }
    let [Point(start), Point(end), Point(apex), Point(center)] = entities else {
        return Err("Expected four chord construction points".into());
    };
    let arc = ParametricCurve::CircularArc {
        center: *center,
        start: *start,
        end: *end,
        normal: XYZ::Z,
        clockwise: apex.y > 0.,
    };
    let projection = arc
        .project_circular_arc(query)
        .map_err(|e| format!("Arc projection: {e:?}"))?;
    let mid = arc.point_at(0.5);
    if (mid - *apex).length() > 1e-4 {
        return Err("Arc midpoint residual exceeds 0.0001 m".into());
    }
    scene.lines.push(line(super::draw::sample(&arc), "#008978"));
    scene
        .lines
        .push(line(vec![xyz(query), xyz(projection.point)], "#db7200"));
    for (point, text) in [(query, "P"), (projection.point, "Q"), (mid, "M")] {
        scene.labels.push(Label {
            point: xyz(point),
            text: text.into(),
        });
    }
    summary["arc"] = json!({"radius_m":(*start-*center).length(),"midpoint_m":xyz(mid),
        "projection_m":xyz(projection.point),"parameter":projection.parameter,
        "distance_m":projection.distance_m,"location":format!("{:?}",projection.location)});
    Ok(())
}
