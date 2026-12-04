use super::{ColliderError, HeightfieldResolution, HeightfieldScale, PhysicsShape};
use rcmg_core::XYZ;
use rcmg_geometry::collinear3d_checked;

impl PhysicsShape {
    /// 验证形状数据，不施加宿主可配置的内存/场景容量上限。
    pub fn validate(&self) -> Result<(), ColliderError> {
        match self {
            Self::Sphere { radius_m } if positive(&[*radius_m]) => Ok(()),
            Self::Box { half_extents_m } if positive_xyz(*half_extents_m) => Ok(()),
            Self::Capsule {
                radius_m,
                half_height_m,
            } if positive(&[*radius_m, *half_height_m]) => {
                if (*radius_m + *half_height_m).is_finite() {
                    Ok(())
                } else {
                    Err(ColliderError::UnrepresentableBounds)
                }
            }
            Self::TriMesh {
                vertices,
                triangles,
            } => validate_tri_mesh(vertices, triangles),
            Self::Heightfield {
                resolution,
                heights,
                scale,
            } => validate_heightfield(*resolution, heights, *scale),
            Self::Sphere { .. } | Self::Box { .. } | Self::Capsule { .. } => {
                Err(ColliderError::InvalidDimensions)
            }
        }
    }

    /// 判断形状是否只能附着于静态刚体。
    pub fn is_static_surface(&self) -> bool {
        matches!(self, Self::TriMesh { .. } | Self::Heightfield { .. })
    }
}

fn positive(values: &[f32]) -> bool {
    values.iter().all(|value| value.is_finite() && *value > 0.0)
}

fn positive_xyz(value: rcmg_core::XYZ<f32>) -> bool {
    positive(&[value.x, value.y, value.z])
}

fn validate_tri_mesh(
    vertices: &[rcmg_core::XYZ<f32>],
    triangles: &[[u32; 3]],
) -> Result<(), ColliderError> {
    if vertices.len() < 3 || triangles.is_empty() {
        return Err(ColliderError::InvalidTriangleMesh);
    }
    if vertices.iter().any(|value| {
        ![value.x, value.y, value.z]
            .iter()
            .all(|axis| axis.is_finite())
    }) {
        return Err(ColliderError::NonFiniteGeometry);
    }
    for indices in triangles {
        if indices
            .iter()
            .any(|index| *index as usize >= vertices.len())
        {
            return Err(ColliderError::InvalidTriangleMesh);
        }
        let [a, b, c] = indices.map(|index| {
            let point = vertices[index as usize];
            XYZ::new(f64::from(point.x), f64::from(point.y), f64::from(point.z))
        });
        // 冷边界只投影数据；拓扑退化由Geometry原认证谓词Owner判定。
        if collinear3d_checked([a, b, c]).map_err(ColliderError::GeometryPredicate)? {
            return Err(ColliderError::InvalidTriangleMesh);
        }
    }
    Ok(())
}

fn validate_heightfield(
    resolution: HeightfieldResolution,
    heights: &[f32],
    scale: HeightfieldScale,
) -> Result<(), ColliderError> {
    let width = resolution.samples_x as usize;
    let depth = resolution.samples_z as usize;
    let Some(sample_count) = width.checked_mul(depth) else {
        return Err(ColliderError::InvalidHeightfield);
    };
    if width < 2
        || depth < 2
        || sample_count != heights.len()
        || !positive(&[scale.span_x_m, scale.height_scale_m, scale.span_z_m])
    {
        return Err(ColliderError::InvalidHeightfield);
    }
    if heights.iter().any(|height| !height.is_finite()) {
        return Err(ColliderError::NonFiniteGeometry);
    }
    if heights
        .iter()
        .any(|height| !(*height * scale.height_scale_m).is_finite())
    {
        return Err(ColliderError::InvalidHeightfield);
    }
    Ok(())
}
