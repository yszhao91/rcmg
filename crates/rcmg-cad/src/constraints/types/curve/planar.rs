//! CAD 参数曲线到通用 RCMG 平面排列能力的适配。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::planar_arrangement::{
    PlanarArrangementCurve, PlanarCurveIntersection, PlanarCurveProjection,
};

use super::ParametricCurve;
#[path = "planar_interval.rs"]
mod interval;

impl PlanarArrangementCurve for ParametricCurve {
    fn interval_is_degenerate(&self, range: (f32, f32), tolerance: f32) -> Option<bool> {
        interval::is_degenerate(self, range, tolerance)
    }

    fn parameter_range(&self) -> (f32, f32) {
        self.domain()
    }

    fn point(&self, parameter: f32) -> [f32; 2] {
        let value = self.point_at(parameter);
        [value.x, value.y]
    }

    fn derivative(&self, parameter: f32) -> [f32; 2] {
        let value = self.jet(parameter).first;
        [value.x, value.y]
    }

    fn is_closed(&self) -> bool {
        matches!(
            self,
            Self::Circle { .. } | Self::Ellipse { .. } | Self::BSpline { closed: true, .. }
        )
    }

    fn intersections(&self, other: &Self, tolerance: f32) -> Vec<PlanarCurveIntersection> {
        self.intersections_with(other, tolerance)
            .into_iter()
            .map(|value| PlanarCurveIntersection {
                point: [value.point.x, value.point.y],
                first_parameter: value.parameter_a,
                second_parameter: value.parameter_b,
                tangent: value.tangent,
            })
            .collect()
    }

    fn self_intersections(&self, tolerance: f32) -> Vec<PlanarCurveIntersection> {
        ParametricCurve::self_intersections(self, tolerance)
            .into_iter()
            .map(|value| PlanarCurveIntersection {
                point: [value.point.x, value.point.y],
                first_parameter: value.parameter_a,
                second_parameter: value.parameter_b,
                tangent: value.tangent,
            })
            .collect()
    }

    fn overlaps(&self, other: &Self, tolerance: f32) -> bool {
        match (self, other) {
            (Self::Line { start: a, end: b }, Self::Line { start: c, end: d }) => {
                let ab = *b - *a;
                let length = ab.length();
                let length_squared = ab.dot(ab);
                if length <= tolerance {
                    return false;
                }
                let collinear = ab.cross(*c - *a).length() <= tolerance * length
                    && ab.cross(*d - *a).length() <= tolerance * length;
                if !collinear {
                    return false;
                }
                let first = (*c - *a).dot(ab) / length_squared;
                let second = (*d - *a).dot(ab) / length_squared;
                let overlap = 1.0_f32.min(first.max(second)) - 0.0_f32.max(first.min(second));
                overlap * length > tolerance
            }
            (
                Self::Circle {
                    center: a, rim: ar, ..
                },
                Self::Circle {
                    center: b, rim: br, ..
                },
            ) => {
                (*a - *b).length() <= tolerance
                    && ((*ar - *a).length() - (*br - *b).length()).abs() <= tolerance
            }
            _ => false,
        }
    }

    fn coincident_interval(
        &self,
        other: &Self,
        range: (f32, f32),
        other_range: (f32, f32),
        tolerance: f32,
    ) -> Option<bool> {
        super::identity::coincident_interval(self, other, range, other_range, tolerance)
    }

    fn project_interval(
        &self,
        point: [f32; 2],
        parameter_start: f32,
        parameter_end: f32,
        _tolerance: f32,
    ) -> Option<PlanarCurveProjection> {
        if !point[0].is_finite()
            || !point[1].is_finite()
            || !parameter_start.is_finite()
            || !parameter_end.is_finite()
        {
            return None;
        }
        let target = XYZ::new(point[0], point[1], 0.0);
        let nearest = self.nearest_parameter(target);
        let (domain_start, domain_end) = self.domain();
        let period = domain_end - domain_start;
        let minimum = parameter_start.min(parameter_end);
        let maximum = parameter_start.max(parameter_end);
        let mut candidates = [nearest, nearest, nearest, parameter_start, parameter_end];
        if self.is_closed() && period.is_finite() && period.abs() > 1.0e-8 {
            candidates[1] = nearest - period;
            candidates[2] = nearest + period;
        }
        let mut best = None;
        for candidate in candidates {
            let parameter = candidate.clamp(minimum, maximum);
            let projected = self.point_at(parameter);
            let delta = projected - target;
            let distance = delta.length();
            if !distance.is_finite() {
                continue;
            }
            if best.is_none_or(|(_, best_distance): (f32, f32)| distance < best_distance) {
                best = Some((parameter, distance));
            }
        }
        best.map(|(parameter, distance)| {
            let projected = self.point_at(parameter);
            PlanarCurveProjection {
                parameter,
                point: [projected.x, projected.y],
                distance,
            }
        })
    }
}
