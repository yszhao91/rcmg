//! 组合草图、三维定位、冲突和交互目标：只编排原ConstraintSolver。
use super::{fixture::Fixture, runner::solve_fixture};
use crate::model::{Label, Output, number};
use rcmg_cad::constraints::Constraint as C;
use serde_json::Value;

pub fn run(kind: &str, v: &Value) -> Result<Output, String> {
    let s = number(v, "scale", 0.25, 4.)? as f32;
    let j = number(v, "perturbation", 0.01, 0.35)? as f32 * s;
    let mut f = Fixture::new();
    let width = v
        .get("target_width_m")
        .map(|_| number(v, "target_width_m", 0.25, 8.))
        .transpose()?
        .unwrap_or(2. * f64::from(s)) as f32;
    let height = v
        .get("target_height_m")
        .map(|_| number(v, "target_height_m", 0.25, 8.))
        .transpose()?
        .unwrap_or(1.5 * f64::from(s)) as f32;
    match kind {
        "rectangle" => rectangle(&mut f, 0., width, height, j),
        "four-bar" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(4. * s, 0., 0., true);
            let c = f.point(s + j, 2. * s, 0., false);
            let d = f.point(4. * s, 2. * s + j, 0., false);
            let coupler = number(v, "coupler_ratio", 2.5, 3.8)? as f32 * s;
            f.plane_lock(c);
            f.plane_lock(d);
            for (entity_a, entity_b, distance) in [(a, c, 2. * s), (c, d, coupler), (d, b, 2. * s)]
            {
                f.constraints.push(C::Distance {
                    entity_a,
                    entity_b,
                    distance,
                });
            }
        }
        "local-region" => {
            rectangle(&mut f, 0., width, height, j);
            // 独立区域保持原尺寸；局部尺寸编辑不能偷偷改写其约束目标。
            rectangle(&mut f, 12. * s, 2. * s, 1.5 * s, 0.);
        }
        "drag" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(5. * s, 0., 0., false);
            f.constraints.push(C::Distance {
                entity_a: a,
                entity_b: b,
                distance: 5. * s,
            });
        }
        "redundant" | "conflict" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(1.5 * s, j, 0., false);
            f.constraints.push(C::Distance {
                entity_a: a,
                entity_b: b,
                distance: 2. * s,
            });
            f.constraints.push(C::Distance {
                entity_a: a,
                entity_b: b,
                distance: if kind == "conflict" { s } else { 2. * s },
            });
            f.constraints.push(C::HorizontalPoints {
                point_a: a,
                point_b: b,
            });
            f.plane_lock(b);
        }
        "budget" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(10. * s, 3. * s, 2. * s, false);
            f.constraints.push(C::Distance {
                entity_a: a,
                entity_b: b,
                distance: s,
            });
        }
        "trilateration" => {
            let a = f.point(0., 0., 0., true);
            let b = f.point(3. * s, 0., 0., true);
            let c = f.point(0., 4. * s, 0., true);
            let d = f.point(j, j, 5. * s + j, false);
            for (anchor, distance) in [(a, 5. * s), (b, 34_f32.sqrt() * s), (c, 41_f32.sqrt() * s)]
            {
                f.constraints.push(C::Distance {
                    entity_a: anchor,
                    entity_b: d,
                    distance,
                });
            }
        }
        _ => return Err("Unknown composite constraint system".into()),
    }
    let mut guided = v.clone();
    if kind == "four-bar" {
        let angle = number(v, "drive_angle_rad", 0.3, 1.3)? as f32;
        guided["drag_entity"] = serde_json::json!(2);
        guided["drag_target"] = serde_json::json!([2. * s * angle.cos(), 2. * s * angle.sin(), 0.]);
    }
    let mut output = solve_fixture(kind, f, &guided)?;
    if matches!(kind, "rectangle" | "local-region") {
        output.summary["dimensional_targets_m"] =
            serde_json::json!({"width":width,"height":height});
        // 标签只读取求解后的原生参数；不把目标尺寸当成已经满足的实测结果。
        let parameters = &output.summary["after_parameters"];
        let point = |i: usize| std::array::from_fn(|axis| parameters[i][axis].as_f64().unwrap());
        let a: [f64; 3] = point(0);
        let b: [f64; 3] = point(1);
        let d: [f64; 3] = point(3);
        for (end, target, name) in [(b, width, "W"), (d, height, "H")] {
            let xyz = |p: [f64; 3]| rcmg_core::XYZ::new(p[0], p[1], p[2]);
            let actual = xyz(a).distance(xyz(end));
            let label = Label {
                point: std::array::from_fn(|axis| (a[axis] + end[axis]) * 0.5),
                text: format!("{name} = {actual:.3} m (target {target:.3})"),
            };
            output.scene.labels.push(label.clone());
            output.frames.last_mut().unwrap().scene.labels.push(label);
        }
    }
    Ok(output)
}
fn rectangle(f: &mut Fixture, x: f32, width: f32, height: f32, j: f32) {
    let a = f.point(x, 0., 0., true);
    let b = f.point(x + width + j, j, 0., false);
    let c = f.point(x + width + j, height - j, 0., false);
    let d = f.point(x + j, height + j, 0., false);
    for p in [b, c, d] {
        f.plane_lock(p);
    }
    f.constraints.extend([
        C::HorizontalPoints {
            point_a: a,
            point_b: b,
        },
        C::VerticalPoints {
            point_a: b,
            point_b: c,
        },
        C::HorizontalPoints {
            point_a: c,
            point_b: d,
        },
        C::VerticalPoints {
            point_a: d,
            point_b: a,
        },
        C::Distance {
            entity_a: a,
            entity_b: b,
            distance: width,
        },
        C::Distance {
            entity_a: a,
            entity_b: d,
            distance: height,
        },
    ]);
}
