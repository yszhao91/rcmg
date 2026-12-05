//! 同向拉伸面的曲线对公共求交消费。
use super::projected_profile::ProjectedProfile;
use crate::exact_face_support_intersection::SupportIntersection;
use crate::{
    ExactFacePairIntersectionError, ExactFacePairRelation, ExactIntersectionCurve3, ExactLine,
};
use rcmg_curve::{Curve, IntersectionType, curve_curve_intersection};
use rcmg_topo::SurfaceGeometry;
pub(super) fn intersect_parallel_extrusions(
    first: &SurfaceGeometry,
    second: &SurfaceGeometry,
    tolerance: f32,
) -> Result<Option<SupportIntersection>, ExactFacePairIntersectionError> {
    let SurfaceGeometry::CurveExtrusion {
        profile: first_profile,
        direction: first_direction,
    } = first
    else {
        return Ok(None);
    };
    let SurfaceGeometry::CurveExtrusion {
        profile: second_profile,
        direction: second_direction,
    } = second
    else {
        return Ok(None);
    };
    let first_length = first_direction.length();
    let second_length = second_direction.length();
    if first_length <= tolerance || second_length <= tolerance {
        return Ok(None);
    }
    let axis = *first_direction / first_length;
    let second_axis = *second_direction / second_length;
    if axis.cross(second_axis).length() > 1.0e-5 {
        return Ok(None);
    }
    let Some(first_curve) = ProjectedProfile::new(first_profile, axis)? else {
        return Ok(None);
    };
    let Some(second_curve) = ProjectedProfile::new(second_profile, axis)? else {
        return Ok(None);
    };
    if profiles_coincident(&first_curve, &second_curve, tolerance) {
        return Ok(Some(SupportIntersection {
            relation: ExactFacePairRelation::Coincident,
            curves: alloc::vec::Vec::new(),
            contact_points: alloc::vec::Vec::new(),
        }));
    }

    let report = curve_curve_intersection(&first_curve, &second_curve, f64::from(tolerance))
        .map_err(ExactFacePairIntersectionError::CurveSearch)?;
    if let Some(first) = report.unresolved.first() {
        return Err(ExactFacePairIntersectionError::CurveSearchIncomplete {
            reason: first.reason,
            unresolved_regions: report.unresolved.len(),
            visited_regions: report.visited_regions,
        });
    }
    let intersections = report.intersections;
    let relation = if intersections.is_empty() {
        ExactFacePairRelation::Disjoint
    } else if intersections
        .iter()
        .all(|value| value.intersection_type != IntersectionType::Transversal)
    {
        ExactFacePairRelation::Tangent
    } else {
        ExactFacePairRelation::Transverse
    };
    let mut curves = alloc::vec::Vec::new();
    for intersection in intersections {
        let origin = first_curve.source(intersection.t1);
        let wide_axis = first_curve.axis;
        let wide_origin = origin - wide_axis * origin.dot(wide_axis);
        let canonical_origin = rcmg_core::XYZ::new(
            wide_origin.x as f32,
            wide_origin.y as f32,
            wide_origin.z as f32,
        );
        if (crate::exact_surface_parameter::widen(canonical_origin) - wide_origin).length()
            > f64::from(tolerance)
        {
            return Err(ExactFacePairIntersectionError::CurveSearch(
                rcmg_curve::CurveIntersectionError::NumericalRange,
            ));
        }
        if curves.iter().any(|curve| match curve {
            ExactIntersectionCurve3::Line(line) => {
                (line.origin - canonical_origin).length() <= tolerance
            }
            _ => false,
        }) {
            continue;
        }
        curves.push(ExactIntersectionCurve3::Line(ExactLine {
            origin: canonical_origin,
            direction: axis,
        }));
    }
    Ok(Some(SupportIntersection {
        relation,
        curves,
        contact_points: alloc::vec::Vec::new(),
    }))
}

fn profiles_coincident(
    first: &ProjectedProfile<'_>,
    second: &ProjectedProfile<'_>,
    tolerance: f32,
) -> bool {
    // 历史九样点重合判定仍属独立开放项；本片没有把它用作新搜索区域的覆盖证书。
    (0..=8).all(|index| {
        let fraction = f64::from(index) / 8.0;
        let first_parameter = first.range.0 + (first.range.1 - first.range.0) * fraction;
        let second_parameter = second.range.0 + (second.range.1 - second.range.0) * fraction;
        (first.evaluate(first_parameter) - second.evaluate(second_parameter)).length()
            <= f64::from(tolerance)
    })
}
