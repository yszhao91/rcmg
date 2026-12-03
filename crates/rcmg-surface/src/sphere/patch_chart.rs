//! 有界球面补片的无极点局部参数标架。

use rcmg_core::{FloatScalar, XYZ};

use super::SphericalSurface;

impl<T: FloatScalar> SphericalSurface<T> {
    /// 为三条短大圆弧围成的球面三角选择稳定局部参数标架。
    ///
    /// 候选极轴只由输入方向构造，因此结果随刚体旋转等变。选择过程排除落在
    /// 球面三角内部的两个参数极点，并最大化极点到全部边界弧的最小距离，避免
    /// 经度在补片边界上失去唯一性。退化或跨越半球的三角返回 `None`。
    pub fn from_spherical_triangle(
        center: XYZ<T>,
        radius: T,
        directions: [XYZ<T>; 3],
    ) -> Option<Self> {
        let epsilon = T::from_f32(1.0e-6);
        let directions = normalize_triangle(directions, epsilon)?;
        let centroid = directions[0] + directions[1] + directions[2];
        if centroid.length() <= epsilon {
            return None;
        }
        let centroid = centroid.normalize();
        if directions
            .iter()
            .any(|direction| direction.dot(centroid) <= epsilon)
        {
            return None;
        }

        let candidates = [
            centroid.cross(directions[0]),
            centroid.cross(directions[1]),
            centroid.cross(directions[2]),
            directions[0] - centroid * directions[0].dot(centroid),
            directions[1] - centroid * directions[1].dot(centroid),
            directions[2] - centroid * directions[2].dot(centroid),
        ];
        let mut best: Option<(T, XYZ<T>)> = None;
        for candidate in candidates {
            if candidate.length() <= epsilon {
                continue;
            }
            let pole = candidate.normalize();
            if inside_spherical_triangle(pole, directions, epsilon)
                || inside_spherical_triangle(pole * (T::zero() - T::one()), directions, epsilon)
            {
                continue;
            }
            let regularity = boundary_regularity_squared(pole, directions, epsilon)?;
            if best.is_none_or(|(best_score, _)| regularity > best_score) {
                best = Some((regularity, pole));
            }
        }
        let (regularity, pole_axis) = best?;
        if regularity <= epsilon * epsilon {
            return None;
        }
        Self::from_frame(center, radius, centroid, pole_axis)
    }
}

fn normalize_triangle<T: FloatScalar>(directions: [XYZ<T>; 3], epsilon: T) -> Option<[XYZ<T>; 3]> {
    if directions
        .iter()
        .any(|direction| direction.length() <= epsilon)
    {
        return None;
    }
    let directions = directions.map(XYZ::normalize);
    let determinant = directions[0].dot(directions[1].cross(directions[2]));
    if determinant.abs() <= epsilon
        || directions[0].dot(directions[1]) <= T::zero() - T::one() + epsilon
        || directions[1].dot(directions[2]) <= T::zero() - T::one() + epsilon
        || directions[2].dot(directions[0]) <= T::zero() - T::one() + epsilon
    {
        return None;
    }
    Some(directions)
}

fn inside_spherical_triangle<T: FloatScalar>(
    point: XYZ<T>,
    directions: [XYZ<T>; 3],
    epsilon: T,
) -> bool {
    let boundaries = [
        (directions[0], directions[1], directions[2]),
        (directions[1], directions[2], directions[0]),
        (directions[2], directions[0], directions[1]),
    ];
    boundaries.into_iter().all(|(start, end, opposite)| {
        let plane = start.cross(end);
        plane.dot(point) * plane.dot(opposite) >= T::zero() - epsilon
    })
}

fn boundary_regularity_squared<T: FloatScalar>(
    pole: XYZ<T>,
    directions: [XYZ<T>; 3],
    epsilon: T,
) -> Option<T> {
    let arcs = [
        (directions[0], directions[1]),
        (directions[1], directions[2]),
        (directions[2], directions[0]),
    ];
    let mut maximum_pole_cosine = T::zero();
    for (start, end) in arcs {
        let positive = nearest_arc_cosine(pole, start, end, epsilon)?;
        let negative = nearest_arc_cosine(pole * (T::zero() - T::one()), start, end, epsilon)?;
        maximum_pole_cosine = maximum_pole_cosine.max(positive.max(negative));
    }
    Some(T::one() - maximum_pole_cosine * maximum_pole_cosine)
}

fn nearest_arc_cosine<T: FloatScalar>(
    point: XYZ<T>,
    start: XYZ<T>,
    end: XYZ<T>,
    epsilon: T,
) -> Option<T> {
    let plane = start.cross(end);
    if plane.length() <= epsilon {
        return None;
    }
    let plane = plane.normalize();
    let projected = point - plane * point.dot(plane);
    if projected.length() > epsilon {
        let projected = projected.normalize();
        if on_minor_arc(projected, start, end, epsilon) {
            return Some(point.dot(projected));
        }
    }
    Some(point.dot(start).max(point.dot(end)))
}

fn on_minor_arc<T: FloatScalar>(point: XYZ<T>, start: XYZ<T>, end: XYZ<T>, epsilon: T) -> bool {
    let orientation = start.cross(end);
    start.cross(point).dot(orientation) >= T::zero() - epsilon
        && point.cross(end).dot(orientation) >= T::zero() - epsilon
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spherical_triangle_chart_is_pole_safe_and_rotation_equivariant() {
        let canonical = [
            XYZ::new(1.0_f32, 0.0, 0.0),
            XYZ::new(0.0, 1.0, 0.0),
            XYZ::new(0.0, 0.0, 1.0),
        ];
        let x_axis = XYZ::new(1.0, 1.0, 1.0).normalize();
        let y_axis = XYZ::new(1.0, -1.0, 0.0).normalize();
        let z_axis = x_axis.cross(y_axis).normalize();
        let rotate = |point: XYZ<f32>| x_axis * point.x + y_axis * point.y + z_axis * point.z;
        let rotated = canonical.map(rotate);
        let first =
            SphericalSurface::from_spherical_triangle(XYZ::new(0.0, 0.0, 0.0), 3.0, canonical)
                .expect("轴对齐球面三角必须具有稳定 chart");
        let second =
            SphericalSurface::from_spherical_triangle(XYZ::new(12.0, -8.0, 20.0), 3.0, rotated)
                .expect("旋转球面三角必须具有稳定 chart");

        assert!((rotate(first.u_axis) - second.u_axis).length() <= 1.0e-6);
        assert!((rotate(first.v_axis) - second.v_axis).length() <= 1.0e-6);
        assert!((rotate(first.pole_axis) - second.pole_axis).length() <= 1.0e-6);
        for (directions, sphere) in [(canonical, first), (rotated, second)] {
            for index in 0..3 {
                let start = directions[index];
                let end = directions[(index + 1) % 3];
                for step in 0..=16 {
                    let fraction = step as f32 / 16.0;
                    let direction = (start * (1.0 - fraction) + end * fraction).normalize();
                    let point = sphere.center + direction * sphere.radius;
                    let (u, v) = sphere.project_point_uv_refined(point);
                    assert!(sphere.derivative_u(u, v).length() > 0.5);
                    assert!((sphere.evaluate(u, v) - point).length() <= 2.0e-5);
                }
            }
        }
    }
}
