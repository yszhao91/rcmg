use rcmg_core::{Quat, XYZ};
use rcmg_geometry::AABB;

use super::{ColliderError, PhysicsShape};

impl PhysicsShape {
    /// 返回形状在刚体局部坐标中的轴对齐包围盒。
    pub fn local_bounds(&self) -> Result<AABB, ColliderError> {
        self.validate()?;
        let bounds = match self {
            Self::Sphere { radius_m } => {
                let half = XYZ::splat(*radius_m);
                AABB::from_min_max(-half, half)
            }
            Self::Box { half_extents_m } => AABB::from_min_max(-*half_extents_m, *half_extents_m),
            Self::Capsule {
                radius_m,
                half_height_m,
            } => {
                let half = XYZ::new(*radius_m, *radius_m + *half_height_m, *radius_m);
                AABB::from_min_max(-half, half)
            }
            Self::TriMesh { vertices, .. } => {
                let mut bounds = AABB::EMPTY;
                for vertex in vertices {
                    include_point(&mut bounds, *vertex);
                }
                bounds
            }
            Self::Heightfield { heights, scale, .. } => {
                let (min_height, max_height) = heights
                    .iter()
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), height| {
                        (min.min(*height), max.max(*height))
                    });
                AABB::from_min_max(
                    XYZ::new(
                        -scale.span_x_m * 0.5,
                        min_height * scale.height_scale_m,
                        -scale.span_z_m * 0.5,
                    ),
                    XYZ::new(
                        scale.span_x_m * 0.5,
                        max_height * scale.height_scale_m,
                        scale.span_z_m * 0.5,
                    ),
                )
            }
        };
        Ok(bounds)
    }

    /// 返回给定刚体位姿下的保守世界轴对齐包围盒。
    ///
    /// 局部包围盒八个角经姿态变换后重新取轴对齐范围；适用于宽相候选生成，
    /// 不代表窄相接触判定。
    pub fn world_bounds(
        &self,
        position: XYZ<f32>,
        rotation: Quat<f32>,
    ) -> Result<AABB, ColliderError> {
        let rotation_length_squared = rotation.length_squared();
        if !finite_xyz(position)
            || ![rotation.x, rotation.y, rotation.z, rotation.w]
                .iter()
                .all(|value| value.is_finite())
            || !rotation_length_squared.is_finite()
            || rotation_length_squared <= f32::MIN_POSITIVE
        {
            return Err(ColliderError::InvalidTransform);
        }

        let local = self.local_bounds()?;
        let rotation = rotation.normalize();
        let mut world = AABB::EMPTY;
        for mask in 0..8 {
            let point = XYZ::new(
                if mask & 1 == 0 {
                    local.min.x
                } else {
                    local.max.x
                },
                if mask & 2 == 0 {
                    local.min.y
                } else {
                    local.max.y
                },
                if mask & 4 == 0 {
                    local.min.z
                } else {
                    local.max.z
                },
            );
            let point = rotation.mul_vec3(point) + position;
            if !finite_xyz(point) {
                return Err(ColliderError::InvalidTransform);
            }
            include_point(&mut world, point);
        }
        Ok(world)
    }
}

fn finite_xyz(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn include_point(bounds: &mut AABB, point: XYZ<f32>) {
    bounds.min = XYZ::new(
        bounds.min.x.min(point.x),
        bounds.min.y.min(point.y),
        bounds.min.z.min(point.z),
    );
    bounds.max = XYZ::new(
        bounds.max.x.max(point.x),
        bounds.max.y.max(point.y),
        bounds.max.z.max(point.z),
    );
}
