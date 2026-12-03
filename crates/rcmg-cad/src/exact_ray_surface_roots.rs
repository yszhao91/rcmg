//! 标准解析支撑面的射线参数方程与实根计算。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_surface::{
    ConicalSurface, CylindricalSurface, PlaneSurface, SphericalSurface, ToroidalSurface,
};

use crate::{ExactRay3, ExactRaySurfaceError, ExactRaySurfaceOptions};

pub(crate) fn plane_roots(
    ray: ExactRay3,
    plane: PlaneSurface<f32>,
    tolerance: f32,
) -> Result<Vec<f32>, ExactRaySurfaceError> {
    let normal = plane.normal(0.0, 0.0);
    let denominator = normal.dot(ray.direction);
    let numerator = normal.dot(plane.origin - ray.origin);
    if denominator.abs() <= tolerance {
        return if numerator.abs() <= tolerance {
            Err(ExactRaySurfaceError::CoincidentRay)
        } else {
            Ok(Vec::new())
        };
    }
    Ok(vec![numerator / denominator])
}

pub(crate) fn cylinder_roots(
    ray: ExactRay3,
    surface: CylindricalSurface<f32>,
    tolerance: f32,
) -> Result<Vec<f32>, ExactRaySurfaceError> {
    let axis = surface.axis.normalize();
    let offset = ray.origin - surface.origin;
    let radial_origin = offset - axis * offset.dot(axis);
    let radial_direction = ray.direction - axis * ray.direction.dot(axis);
    quadratic_roots(
        [
            radial_origin.dot(radial_origin) - surface.radius * surface.radius,
            2.0 * radial_origin.dot(radial_direction),
            radial_direction.dot(radial_direction),
        ],
        tolerance,
    )
}

pub(crate) fn cone_roots(
    ray: ExactRay3,
    surface: ConicalSurface<f32>,
    tolerance: f32,
) -> Result<Vec<f32>, ExactRaySurfaceError> {
    let axis = surface.axis.normalize();
    let offset = ray.origin - surface.apex;
    let origin_height = offset.dot(axis);
    let direction_height = ray.direction.dot(axis);
    let radial_origin = offset - axis * origin_height;
    let radial_direction = ray.direction - axis * direction_height;
    let slope_squared = surface.half_angle.tan().powi(2);
    quadratic_roots(
        [
            radial_origin.dot(radial_origin) - slope_squared * origin_height * origin_height,
            2.0 * (radial_origin.dot(radial_direction)
                - slope_squared * origin_height * direction_height),
            radial_direction.dot(radial_direction)
                - slope_squared * direction_height * direction_height,
        ],
        tolerance,
    )
}

pub(crate) fn sphere_roots(
    ray: ExactRay3,
    surface: SphericalSurface<f32>,
    tolerance: f32,
) -> Result<Vec<f32>, ExactRaySurfaceError> {
    let offset = ray.origin - surface.center;
    quadratic_roots(
        [
            offset.dot(offset) - surface.radius * surface.radius,
            2.0 * offset.dot(ray.direction),
            1.0,
        ],
        tolerance,
    )
}

pub(crate) fn torus_roots(
    ray: ExactRay3,
    surface: ToroidalSurface<f32>,
    options: ExactRaySurfaceOptions,
) -> Result<Vec<f32>, ExactRaySurfaceError> {
    use rcmg_geometry::ray_torus::{
        TorusIntersectionError, TorusIntersectionOptions, torus_line_intersections,
    };
    // CAD 只映射现有坐标和求解参数；全根、含负参数的合同由公共核保留。
    torus_line_intersections(
        &rcmg_geometry::Ray {
            origin: ray.origin,
            direction: ray.direction,
        },
        surface.center,
        surface.axis,
        surface.major_radius,
        surface.minor_radius,
        TorusIntersectionOptions {
            parameter_tolerance: f64::from(options.root_parameter_tolerance),
            geometric_tolerance: f64::from(options.geometric_tolerance),
            value_tolerance: f64::from(options.root_value_tolerance),
            max_subdivisions: options.max_root_iterations,
        },
    )
    .map_err(|error| match error {
        TorusIntersectionError::InvalidRay | TorusIntersectionError::InvalidOptions => {
            ExactRaySurfaceError::InvalidInput
        }
        TorusIntersectionError::InvalidTorus => ExactRaySurfaceError::DegenerateSurface,
        _ => ExactRaySurfaceError::RootIsolation,
    })
}

fn quadratic_roots(
    coefficients: [f32; 3],
    tolerance: f32,
) -> Result<Vec<f32>, ExactRaySurfaceError> {
    let [constant, linear, quadratic] = coefficients;
    if coefficients.iter().any(|value| !value.is_finite()) {
        return Err(ExactRaySurfaceError::DegenerateSurface);
    }
    if quadratic.abs() <= tolerance {
        if linear.abs() <= tolerance {
            return if constant.abs() <= tolerance {
                Err(ExactRaySurfaceError::CoincidentRay)
            } else {
                Ok(Vec::new())
            };
        }
        return Ok(vec![-constant / linear]);
    }
    let discriminant = linear * linear - 4.0 * quadratic * constant;
    if discriminant < -tolerance {
        return Ok(Vec::new());
    }
    if discriminant.abs() <= tolerance {
        return Ok(vec![-linear / (2.0 * quadratic)]);
    }
    let square_root = discriminant.sqrt();
    let q = -0.5 * (linear + linear.signum() * square_root);
    let mut roots = if q.abs() <= tolerance {
        vec![
            (-linear - square_root) / (2.0 * quadratic),
            (-linear + square_root) / (2.0 * quadratic),
        ]
    } else {
        vec![q / quadratic, constant / q]
    };
    roots.sort_by(f32::total_cmp);
    Ok(roots)
}
