//! f64 射线与基础图元查询；三角形采用射线坐标变换和有符号边函数。
use super::ray::{Ray3, RayError, RayHit, make_hit, normalize, validate_point};
use rcmg_core::XYZ;

/// 查询射线与 AABB 的最近非负边界距离；起点在盒内时返回离开的面。
pub fn ray_aabb(
    ray: &Ray3,
    minimum: XYZ<f64>,
    maximum: XYZ<f64>,
) -> Result<Option<RayHit>, RayError> {
    validate_point(minimum)?;
    validate_point(maximum)?;
    if minimum.x > maximum.x || minimum.y > maximum.y || minimum.z > maximum.z {
        return Err(RayError::InvalidBounds);
    }

    let origin_point = ray.origin();
    let direction_vector = ray.direction();
    let origin = [origin_point.x, origin_point.y, origin_point.z];
    let direction = [direction_vector.x, direction_vector.y, direction_vector.z];
    let low = [minimum.x, minimum.y, minimum.z];
    let high = [maximum.x, maximum.y, maximum.z];
    let mut near = f64::NEG_INFINITY;
    let mut far = f64::INFINITY;
    for axis in 0..3 {
        if direction[axis] == 0.0 {
            if origin[axis] < low[axis] || origin[axis] > high[axis] {
                return Ok(None);
            }
            continue;
        }
        let first = (low[axis] - origin[axis]) / direction[axis];
        let second = (high[axis] - origin[axis]) / direction[axis];
        if !first.is_finite() || !second.is_finite() {
            return Err(RayError::NumericalOverflow);
        }
        near = near.max(first.min(second));
        far = far.min(first.max(second));
        if near > far {
            return Ok(None);
        }
    }
    if far < 0.0 {
        return Ok(None);
    }
    let distance = if near >= 0.0 { near } else { far };
    make_hit(ray, distance, None).map(Some)
}

/// 查询射线与球的最近非负表面命中；用最近点距离构造弦长，减少判别式消减。
pub fn ray_sphere(ray: &Ray3, center: XYZ<f64>, radius: f64) -> Result<Option<RayHit>, RayError> {
    validate_point(center)?;
    if !radius.is_finite() {
        return Err(RayError::NonFiniteInput);
    }
    if radius < 0.0 {
        return Err(RayError::InvalidRadius);
    }
    if radius > super::ray::MAX_COORDINATE {
        return Err(RayError::CoordinateOutOfRange);
    }

    let direction = ray.direction();
    let to_center = center - ray.origin();
    let center_distance = dot(to_center, direction);
    let perpendicular = to_center - direction * center_distance;
    let perpendicular_distance = length(perpendicular);
    if !center_distance.is_finite() || !perpendicular_distance.is_finite() {
        return Err(RayError::NumericalOverflow);
    }
    if perpendicular_distance > radius {
        return Ok(None);
    }
    let half_chord = ((radius - perpendicular_distance) * (radius + perpendicular_distance)).sqrt();
    let near = center_distance - half_chord;
    let far = center_distance + half_chord;
    let distance = if near >= 0.0 {
        near
    } else if far >= 0.0 {
        far
    } else {
        return Ok(None);
    };
    make_hit(ray, distance, None).map(Some)
}

/// 查询双面射线与平面；平行或交点在射线后方返回 `None`。
pub fn ray_plane(
    ray: &Ray3,
    point: XYZ<f64>,
    normal: XYZ<f64>,
) -> Result<Option<RayHit>, RayError> {
    validate_point(point)?;
    let normal = normalize(normal).ok_or_else(|| {
        if [normal.x, normal.y, normal.z]
            .into_iter()
            .all(f64::is_finite)
        {
            RayError::InvalidPlaneNormal
        } else {
            RayError::NonFiniteInput
        }
    })?;
    let denominator = dot(normal, ray.direction());
    if denominator == 0.0 {
        return Ok(None);
    }
    let distance = dot(point - ray.origin(), normal) / denominator;
    if !distance.is_finite() {
        return Err(RayError::NumericalOverflow);
    }
    if distance < 0.0 {
        return Ok(None);
    }
    make_hit(ray, distance, None).map(Some)
}

/// 查询双面射线与三角形；返回按 a、b、c 顺序的重心坐标。
///
/// 平移、主轴置换和剪切将射线变换到 z 轴，再用有符号边函数判定覆盖，避免固定面积阈值。
pub fn ray_triangle(
    ray: &Ray3,
    a: XYZ<f64>,
    b: XYZ<f64>,
    c: XYZ<f64>,
) -> Result<Option<RayHit>, RayError> {
    validate_point(a)?;
    validate_point(b)?;
    validate_point(c)?;
    let origin_point = ray.origin();
    let direction_vector = ray.direction();
    let origin = [origin_point.x, origin_point.y, origin_point.z];
    let direction = [direction_vector.x, direction_vector.y, direction_vector.z];
    let points = [a, b, c].map(|point| {
        [
            point.x - origin[0],
            point.y - origin[1],
            point.z - origin[2],
        ]
    });

    let kz = (0..3)
        .max_by(|left, right| direction[*left].abs().total_cmp(&direction[*right].abs()))
        .expect("三维方向必有主轴");
    let kx = (kz + 1) % 3;
    let ky = (kx + 1) % 3;
    let dz = direction[kz];
    let shear_x = -direction[kx] / dz;
    let shear_y = -direction[ky] / dz;
    let transformed = points.map(|point| {
        [
            point[kx] + shear_x * point[kz],
            point[ky] + shear_y * point[kz],
            point[kz],
        ]
    });
    if transformed.iter().flatten().any(|value| !value.is_finite()) {
        return Err(RayError::NumericalOverflow);
    }

    // 相邻三角形共享边时，端点顺序相反会得到符号相反的同一乘积差。
    let edge0 = difference_of_products(
        transformed[1][0],
        transformed[2][1],
        transformed[1][1],
        transformed[2][0],
    );
    let edge1 = difference_of_products(
        transformed[2][0],
        transformed[0][1],
        transformed[2][1],
        transformed[0][0],
    );
    let edge2 = difference_of_products(
        transformed[0][0],
        transformed[1][1],
        transformed[0][1],
        transformed[1][0],
    );
    let has_negative = edge0 < 0.0 || edge1 < 0.0 || edge2 < 0.0;
    let has_positive = edge0 > 0.0 || edge1 > 0.0 || edge2 > 0.0;
    if has_negative && has_positive {
        return Ok(None);
    }
    let determinant = edge0 + edge1 + edge2;
    if determinant == 0.0 {
        return Ok(None);
    }

    let inverse_dz = 1.0 / dz;
    let t_scaled = edge0 * (transformed[0][2] * inverse_dz)
        + edge1 * (transformed[1][2] * inverse_dz)
        + edge2 * (transformed[2][2] * inverse_dz);
    let distance = t_scaled / determinant;
    if !distance.is_finite() {
        return Err(RayError::NumericalOverflow);
    }
    if distance < 0.0 {
        return Ok(None);
    }
    let barycentric = [edge0, edge1, edge2].map(|edge| edge / determinant);
    if barycentric.iter().any(|value| !value.is_finite()) {
        return Err(RayError::NumericalOverflow);
    }
    make_hit(ray, distance, Some(barycentric)).map(Some)
}

fn difference_of_products(a: f64, b: f64, c: f64, d: f64) -> f64 {
    a.mul_add(b, -(c * d))
}

fn dot(a: XYZ<f64>, b: XYZ<f64>) -> f64 {
    a.x.mul_add(b.x, a.y.mul_add(b.y, a.z * b.z))
}

fn length(v: XYZ<f64>) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}
