//! 组合草图、三维定位、冲突和交互目标：只编排原ConstraintSolver。
use super::{fixture::Fixture, runner::solve_fixture};
use crate::model::{Output, number};
use rcmg_cad::constraints::Constraint as C;
use serde_json::Value;

pub fn run(kind: &str, v: &Value) -> Result<Output, String> {
    let s = number(v, "scale", 0.25, 4.)? as f32;
    let j = number(v, "perturbation", 0.01, 0.35)? as f32 * s;
    let mut f = Fixture::new();
    match kind {
        "rectangle" => rectangle(&mut f, 0., s, j),
        "local-region" => {
            rectangle(&mut f, 0., s, j);
            rectangle(&mut f, 8. * s, s, 0.);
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
    solve_fixture(kind, f, v)
}
fn rectangle(f: &mut Fixture, x: f32, s: f32, j: f32) {
    let a = f.point(x, 0., 0., true);
    let b = f.point(x + 2. * s + j, j, 0., false);
    let c = f.point(x + 2. * s + j, 1.5 * s - j, 0., false);
    let d = f.point(x + j, 1.5 * s + j, 0., false);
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
            distance: 2. * s,
        },
        C::Distance {
            entity_a: a,
            entity_b: d,
            distance: 1.5 * s,
        },
    ]);
}
