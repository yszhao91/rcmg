//! 整条短直交线已落在请求容差球内时，返回显式点接触，不交给边图制造零长边。
use super::{ExactIntersectionCurve3, ExactIntersectionInterval};
use rcmg_core::XYZ;
use rcmg_geometry::point_distance::{
    PointDistanceRelation, classify_interval_point_distance, plane_point_interval_f32,
};
use rcmg_scalar::Interval64;

pub(super) fn certify(
    curve: &ExactIntersectionCurve3,
    interval: ExactIntersectionInterval,
    tolerance: f32,
) -> Option<XYZ<f32>> {
    let ExactIntersectionCurve3::Line(line) = curve else {
        return None;
    };
    let low = f64::from(interval.start.min(interval.end));
    let high = f64::from(interval.start.max(interval.end));
    let point = line.point_at(((low + high) * 0.5) as f32);
    let bounds = plane_point_interval_f32(
        line.origin,
        line.direction,
        XYZ::ZERO,
        [
            Interval64::new(low, high).ok()?,
            Interval64::point(0.0).ok()?,
        ],
    )
    .ok()?;
    matches!(
        classify_interval_point_distance(bounds, point, tolerance),
        Ok(PointDistanceRelation::Within)
    )
    .then_some(point)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ExactCircle3, ExactLine};

    #[test]
    fn contact_requires_the_whole_native_line_inside_the_original_world_budget() {
        let line = ExactIntersectionCurve3::Line(ExactLine {
            origin: XYZ::ZERO,
            direction: XYZ::X,
        });
        assert!(
            certify(
                &line,
                ExactIntersectionInterval {
                    start: -4e-6,
                    end: 4e-6
                },
                1e-5
            )
            .is_some()
        );
        assert!(
            certify(
                &line,
                ExactIntersectionInterval {
                    start: -2e-5,
                    end: 2e-5
                },
                1e-5
            )
            .is_none()
        );
        let survey = ExactIntersectionCurve3::Line(ExactLine {
            origin: XYZ::new(1e8, 0.0, 0.0),
            direction: XYZ::X,
        });
        // f32端点相同不能证明实际整段在容差内，更不能直接吞成点接触。
        assert!(
            certify(
                &survey,
                ExactIntersectionInterval {
                    start: 0.0,
                    end: 0.001
                },
                1e-5
            )
            .is_none()
        );
        let circle = ExactIntersectionCurve3::Circle(ExactCircle3 {
            center: XYZ::ZERO,
            normal: XYZ::Z,
            radius: 1.0,
        });
        assert!(
            certify(
                &circle,
                ExactIntersectionInterval {
                    start: 0.0,
                    end: core::f32::consts::TAU
                },
                1e-5
            )
            .is_none()
        );
    }
}
