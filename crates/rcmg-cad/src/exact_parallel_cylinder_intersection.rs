//! 平行轴圆柱支撑面的解析相交；适用于任意位置、半径及反向轴。

use rcmg_surface::CylindricalSurface;

use crate::exact_face_support_intersection::SupportIntersection;
use crate::{ExactFacePairRelation, ExactIntersectionCurve3, ExactLine};

pub(crate) fn intersect(
    first: CylindricalSurface<f32>,
    second: CylindricalSurface<f32>,
    tolerance: f32,
) -> Option<SupportIntersection> {
    let axis = first.axis.normalize();
    if axis.cross(second.axis.normalize()).length() > tolerance {
        return None;
    }
    let offset = second.origin - first.origin;
    let radial = offset - axis * offset.dot(axis);
    let distance = radial.length();
    let difference = (first.radius - second.radius).abs();
    let mut result = SupportIntersection {
        relation: ExactFacePairRelation::Disjoint,
        curves: alloc::vec::Vec::new(),
        contact_points: alloc::vec::Vec::new(),
    };
    if distance <= tolerance {
        if difference <= tolerance {
            result.relation = ExactFacePairRelation::Coincident;
        }
        return Some(result);
    }
    if distance > first.radius + second.radius + tolerance || distance < difference - tolerance {
        return Some(result);
    }
    let direction = radial / distance;
    let along = (first.radius * first.radius - second.radius * second.radius + distance * distance)
        / (2.0 * distance);
    let height = (first.radius * first.radius - along * along)
        .max(0.0)
        .sqrt();
    let center = first.origin + direction * along;
    let tangent = (distance - first.radius - second.radius).abs() <= tolerance
        || (distance - difference).abs() <= tolerance;
    result.relation = if tangent {
        ExactFacePairRelation::Tangent
    } else {
        ExactFacePairRelation::Transverse
    };
    if tangent {
        result.curves.push(ExactIntersectionCurve3::Line(ExactLine {
            origin: center,
            direction: axis,
        }));
    } else {
        let perpendicular = axis.cross(direction) * height;
        for origin in [center + perpendicular, center - perpendicular] {
            result.curves.push(ExactIntersectionCurve3::Line(ExactLine {
                origin,
                direction: axis,
            }));
        }
    }
    Some(result)
}
