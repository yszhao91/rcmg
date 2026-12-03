//! 标准解析支撑面的面对求交分派。

extern crate alloc;

#[cfg(test)]
mod tests;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_topo::SurfaceGeometry;

use crate::{
    ExactFacePairIntersectionError, ExactFacePairRelation, ExactIntersectionCurve3, ExactPlane,
    PlaneCylinderIntersection, PlanePlaneIntersection, PlaneSphereIntersection,
    SphereSphereIntersection, intersect_plane_cone, intersect_plane_cylinder,
    intersect_plane_sphere, intersect_planes, intersect_spheres, parameterize_elliptic_conic,
};

/// 无限支撑面的求交语义。
pub(crate) struct SupportIntersection {
    pub(crate) relation: ExactFacePairRelation,
    pub(crate) curves: Vec<ExactIntersectionCurve3>,
    pub(crate) contact_points: Vec<XYZ<f32>>,
}

pub(crate) fn intersect_analytic_supports(
    first: &SurfaceGeometry,
    second: &SurfaceGeometry,
    tolerance: f32,
) -> Result<SupportIntersection, ExactFacePairIntersectionError> {
    let mut result = SupportIntersection {
        relation: ExactFacePairRelation::Transverse,
        curves: Vec::new(),
        contact_points: Vec::new(),
    };
    match (first, second) {
        (SurfaceGeometry::Cylinder(a), SurfaceGeometry::Cylinder(b)) => {
            return crate::exact_parallel_cylinder_intersection::intersect(*a, *b, tolerance)
                .ok_or_else(|| {
                    crate::exact_face_pair_intersection::unsupported_surface_pair(first, second)
                });
        }
        (SurfaceGeometry::Plane(a), SurfaceGeometry::Plane(b)) => {
            match intersect_planes(plane(*a, tolerance)?, plane(*b, tolerance)?, tolerance)
                .map_err(ExactFacePairIntersectionError::Plane)?
            {
                PlanePlaneIntersection::Coincident => {
                    result.relation = ExactFacePairRelation::Coincident
                }
                PlanePlaneIntersection::Parallel => {
                    result.relation = ExactFacePairRelation::Disjoint
                }
                PlanePlaneIntersection::Line(value) => {
                    result.curves.push(ExactIntersectionCurve3::Line(value))
                }
            }
        }
        (SurfaceGeometry::Plane(plane_value), SurfaceGeometry::Sphere(sphere))
        | (SurfaceGeometry::Sphere(sphere), SurfaceGeometry::Plane(plane_value)) => {
            match intersect_plane_sphere(plane(*plane_value, tolerance)?, *sphere, tolerance)
                .map_err(ExactFacePairIntersectionError::Quadric)?
            {
                PlaneSphereIntersection::Empty => result.relation = ExactFacePairRelation::Disjoint,
                PlaneSphereIntersection::Tangent(point) => tangent(&mut result, point),
                PlaneSphereIntersection::Circle(value) => {
                    result.curves.push(ExactIntersectionCurve3::Circle(value))
                }
            }
        }
        (SurfaceGeometry::Sphere(a), SurfaceGeometry::Sphere(b)) => {
            match intersect_spheres(*a, *b, tolerance)
                .map_err(ExactFacePairIntersectionError::Quadric)?
            {
                SphereSphereIntersection::Coincident => {
                    result.relation = ExactFacePairRelation::Coincident
                }
                SphereSphereIntersection::Empty => {
                    result.relation = ExactFacePairRelation::Disjoint
                }
                SphereSphereIntersection::Tangent(point) => tangent(&mut result, point),
                SphereSphereIntersection::Circle(value) => {
                    result.curves.push(ExactIntersectionCurve3::Circle(value))
                }
            }
        }
        (SurfaceGeometry::Plane(plane_value), SurfaceGeometry::Cylinder(cylinder))
        | (SurfaceGeometry::Cylinder(cylinder), SurfaceGeometry::Plane(plane_value)) => {
            match intersect_plane_cylinder(plane(*plane_value, tolerance)?, *cylinder, tolerance)
                .map_err(ExactFacePairIntersectionError::Quadric)?
            {
                PlaneCylinderIntersection::Empty => {
                    result.relation = ExactFacePairRelation::Disjoint
                }
                PlaneCylinderIntersection::TangentLine(value) => {
                    result.relation = ExactFacePairRelation::Tangent;
                    result.curves.push(ExactIntersectionCurve3::Line(value));
                }
                PlaneCylinderIntersection::ParallelLines(values) => {
                    result
                        .curves
                        .extend(values.into_iter().map(ExactIntersectionCurve3::Line));
                }
                PlaneCylinderIntersection::Circle(value) => {
                    result.curves.push(ExactIntersectionCurve3::Circle(value))
                }
                PlaneCylinderIntersection::Ellipse(value) => {
                    result.curves.push(ExactIntersectionCurve3::Ellipse(value))
                }
            }
        }
        (SurfaceGeometry::Plane(plane_value), SurfaceGeometry::Cone(cone))
        | (SurfaceGeometry::Cone(cone), SurfaceGeometry::Plane(plane_value)) => {
            let conic = intersect_plane_cone(plane(*plane_value, tolerance)?, *cone, tolerance)
                .map_err(ExactFacePairIntersectionError::Conic)?;
            match conic.kind {
                crate::ExactConicKind::Circle | crate::ExactConicKind::Ellipse => {
                    result.curves.push(ExactIntersectionCurve3::Ellipse(
                        parameterize_elliptic_conic(conic, tolerance)
                            .map_err(ExactFacePairIntersectionError::ConicParameter)?,
                    ));
                }
                crate::ExactConicKind::ApexPoint => tangent(&mut result, cone.apex),
                kind => return Err(ExactFacePairIntersectionError::UnsupportedConic(kind)),
            }
        }
        _ if coincident_standard(first, second, tolerance) => {
            result.relation = ExactFacePairRelation::Coincident;
        }
        _ => {
            return Err(
                crate::exact_face_pair_intersection::unsupported_surface_pair(first, second),
            );
        }
    }
    Ok(result)
}

fn plane(
    surface: rcmg_surface::PlaneSurface<f32>,
    tolerance: f32,
) -> Result<ExactPlane, ExactFacePairIntersectionError> {
    ExactPlane::from_frame(surface.origin, surface.u_axis, surface.v_axis, tolerance)
        .map_err(ExactFacePairIntersectionError::Plane)
}

fn tangent(result: &mut SupportIntersection, point: XYZ<f32>) {
    result.relation = ExactFacePairRelation::Tangent;
    result.contact_points.push(point);
}

/// 判断两个曲面是否表示同一个无限几何支撑。
///
/// 该判定不比较面的裁剪域，供拓扑算法识别同一支撑面上的人工分区接缝。
pub(crate) fn supports_are_coincident(
    first: &SurfaceGeometry,
    second: &SurfaceGeometry,
    tolerance: f32,
) -> bool {
    coincident_standard(first, second, tolerance)
        || coincident_curve_extrusion_supports(first, second, tolerance)
        || crate::exact_curve_extrusion_intersection::intersect(first, second, tolerance).is_ok_and(
            |intersection| {
                intersection
                    .is_some_and(|value| value.relation == ExactFacePairRelation::Coincident)
            },
        )
        || crate::exact_curve_extrusion_intersection::intersect(second, first, tolerance).is_ok_and(
            |intersection| {
                intersection
                    .is_some_and(|value| value.relation == ExactFacePairRelation::Coincident)
            },
        )
}

/// 比较曲线拉伸面的无限支撑，刻意忽略有限母线的起止参数。
fn coincident_curve_extrusion_supports(
    first: &SurfaceGeometry,
    second: &SurfaceGeometry,
    tolerance: f32,
) -> bool {
    let (
        SurfaceGeometry::CurveExtrusion {
            profile: first_profile,
            direction: first_direction,
        },
        SurfaceGeometry::CurveExtrusion {
            profile: second_profile,
            direction: second_direction,
        },
    ) = (first, second)
    else {
        return false;
    };
    if first_direction.length() <= tolerance
        || second_direction.length() <= tolerance
        || !parallel(*first_direction, *second_direction, tolerance)
    {
        return false;
    }

    if let (
        Some((first_center, first_normal, first_radius)),
        Some((second_center, second_normal, second_radius)),
    ) = (
        circular_profile_support(first_profile),
        circular_profile_support(second_profile),
    ) {
        let axis = first_direction.normalize();
        return near(first_radius, second_radius, tolerance)
            && parallel(first_normal, second_normal, tolerance)
            && parallel(first_normal, axis, tolerance)
            && parallel(second_normal, axis, tolerance)
            && (second_center - first_center).cross(axis).length() <= tolerance;
    }

    let (
        rcmg_topo::CurveGeometry::Line {
            start: first_start,
            end: first_end,
        },
        rcmg_topo::CurveGeometry::Line {
            start: second_start,
            end: second_end,
        },
    ) = (first_profile, second_profile)
    else {
        return false;
    };
    let first_normal = (*first_end - *first_start).cross(*first_direction);
    let second_normal = (*second_end - *second_start).cross(*second_direction);
    if first_normal.length() <= tolerance
        || second_normal.length() <= tolerance
        || !parallel(first_normal, second_normal, tolerance)
    {
        return false;
    }
    (*second_start - *first_start)
        .dot(first_normal.normalize())
        .abs()
        <= tolerance
}

fn circular_profile_support(
    profile: &rcmg_topo::CurveGeometry,
) -> Option<(XYZ<f32>, XYZ<f32>, f32)> {
    match profile {
        rcmg_topo::CurveGeometry::Arc { center, radius, .. } => {
            Some((*center, XYZ::new(0.0, 0.0, 1.0), *radius))
        }
        rcmg_topo::CurveGeometry::CircularArc {
            center,
            normal,
            radius,
            ..
        } => Some((*center, *normal, *radius)),
        _ => None,
    }
}

fn coincident_standard(first: &SurfaceGeometry, second: &SurfaceGeometry, tolerance: f32) -> bool {
    match (first, second) {
        (SurfaceGeometry::Plane(a), SurfaceGeometry::Plane(b)) => {
            let first_normal = a.u_axis.cross(a.v_axis);
            let second_normal = b.u_axis.cross(b.v_axis);
            first_normal.length() > tolerance
                && second_normal.length() > tolerance
                && parallel(first_normal, second_normal, tolerance)
                && (b.origin - a.origin).dot(first_normal.normalize()).abs() <= tolerance
        }
        (SurfaceGeometry::Cylinder(a), SurfaceGeometry::Cylinder(b)) => {
            near(a.radius, b.radius, tolerance)
                && parallel(a.axis, b.axis, tolerance)
                && (b.origin - a.origin).cross(a.axis.normalize()).length() <= tolerance
        }
        (SurfaceGeometry::Sphere(a), SurfaceGeometry::Sphere(b)) => {
            (a.center - b.center).length() <= tolerance && near(a.radius, b.radius, tolerance)
        }
        (SurfaceGeometry::Cone(a), SurfaceGeometry::Cone(b)) => {
            (a.apex - b.apex).length() <= tolerance
                && parallel(a.axis, b.axis, tolerance)
                && near(a.half_angle, b.half_angle, tolerance)
        }
        (SurfaceGeometry::Torus(a), SurfaceGeometry::Torus(b)) => {
            (a.center - b.center).length() <= tolerance
                && parallel(a.axis, b.axis, tolerance)
                && near(a.major_radius, b.major_radius, tolerance)
                && near(a.minor_radius, b.minor_radius, tolerance)
        }
        _ => false,
    }
}

fn parallel(first: XYZ<f32>, second: XYZ<f32>, tolerance: f32) -> bool {
    first.normalize().cross(second.normalize()).length() <= tolerance
}

fn near(first: f32, second: f32, tolerance: f32) -> bool {
    (first - second).abs() <= tolerance
}
