//! 以切线正交性和法距核对求解，覆盖端点和内点。

use super::curves::{build, curve};
use rcmg_cad::constraints::{ConstraintSolver, EntityId};
use rcmg_cad::constraints::{ContinuityOrder, GeometricEntity, TangentAlignment};
#[test]
fn all_native_families_at_both_ends_and_inside() {
    for shape in [
        "line",
        "circle",
        "arc",
        "ellipse",
        "elliptic-arc",
        "parabola",
        "hyperbola",
        "rational",
        "bezier",
        "bspline",
    ] {
        for fraction in [0., 0.25, 0.5, 1.] {
            let input = super::curve_options::Input {
                shape,
                fraction,
                solve_parameter: false,
            };
            let f = build(
                "PointCurveDistance",
                1.,
                0.15,
                input,
                ContinuityOrder::G0,
                TangentAlignment::Any,
            )
            .unwrap()
            .unwrap();
            let mut solver = ConstraintSolver::new();
            for entity in f.entities {
                solver.add_entity(entity);
            }
            for id in f.fixed {
                solver.fix_entity(id);
            }
            for relation in f.constraints {
                solver.add_constraint(relation).unwrap();
            }
            let result = solver.solve().unwrap();
            assert!(
                result.converged,
                "{shape} {fraction}: {:?}",
                result.termination
            );
            let GeometricEntity::Point(p) = solver.get_entity(EntityId(2)).unwrap() else {
                panic!()
            };
            let original = curve(shape, 1.).unwrap();
            let (lo, hi) = original.domain();
            let jet = original.jet(lo + (hi - lo) * fraction);
            let delta = *p - jet.point;
            assert!((delta.length() - 1.).abs() < 2e-5, "{shape} {fraction}");
            assert!(
                delta.dot(jet.first).abs() < 2e-5 * jet.first.length(),
                "{shape} {fraction}"
            );
        }
    }
}
