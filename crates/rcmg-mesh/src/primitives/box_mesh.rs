//! 规范OBB追加为既有索引三角网格；先构造全部顶点再发布，失败不污染目标。
use crate::IndexedTriangleMesh;
use rcmg_core::XYZ;
use rcmg_geometry::OBB;

/// 盒网格输入或显式顶点预算无效。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoxMeshError {
    /// 坐标、半轴、标架无效，或结果无法表示为有限f32。
    InvalidBox,
    /// 顶点容量超过调用方预算。
    VertexBudget {
        /// 申请的总顶点数。
        requested: usize,
        /// 调用方的总顶点上限。
        maximum: usize,
    },
}

impl core::fmt::Display for BoxMeshError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidBox => f.write_str("盒网格需要有限坐标、正半轴和正交单位标架"),
            Self::VertexBudget { requested, maximum } => {
                write!(f, "顶点数{requested}超过预算{maximum}")
            }
        }
    }
}
impl core::error::Error for BoxMeshError {}

/// 追加8顶点/12三角形的OBB表面；坐标及半轴采用同一长度单位。
/// 计算保持f64，输出边界检查f32可表示性。只追加，不重新索引既有网格。
pub fn append_obb_mesh(
    mesh: &mut IndexedTriangleMesh,
    cuboid: &OBB<f64>,
    vertex_limit: usize,
) -> Result<(), BoxMeshError> {
    let requested = mesh
        .vertices
        .len()
        .checked_add(8)
        .ok_or(BoxMeshError::VertexBudget {
            requested: usize::MAX,
            maximum: vertex_limit,
        })?;
    if requested > vertex_limit {
        return Err(BoxMeshError::VertexBudget {
            requested,
            maximum: vertex_limit,
        });
    }
    let center = XYZ::new(cuboid.center.x(), cuboid.center.y(), cuboid.center.z());
    let [right, up, forward] = [cuboid.axes.x_axis, cuboid.axes.y_axis, cuboid.axes.z_axis];
    let half = XYZ::new(
        cuboid.half_extents.x(),
        cuboid.half_extents.y(),
        cuboid.half_extents.z(),
    );
    if [center, right, up, forward, half]
        .iter()
        .any(|v| !v.x.is_finite() || !v.y.is_finite() || !v.z.is_finite())
        || half.x <= 0.0
        || half.y <= 0.0
        || half.z <= 0.0
        || [right, up, forward]
            .iter()
            .any(|v| (v.length_squared() - 1.0).abs() > 1.0e-9)
        || right.dot(up).abs() > 1.0e-9
        || right.dot(forward).abs() > 1.0e-9
        || up.dot(forward).abs() > 1.0e-9
    {
        return Err(BoxMeshError::InvalidBox);
    }
    let mut vertices = [[0.0_f32; 3]; 8];
    for (target, (ax, ay, az)) in vertices.iter_mut().zip([
        (-1., -1., -1.),
        (1., -1., -1.),
        (1., 1., -1.),
        (-1., 1., -1.),
        (-1., -1., 1.),
        (1., -1., 1.),
        (1., 1., 1.),
        (-1., 1., 1.),
    ]) {
        // 保持既有铁路网格的求值分组及顶点序号，避免来源指纹无故变化。
        let p = center + (right * (ax * half.x) + (up * (ay * half.y) + forward * (az * half.z)));
        *target = [p.x as f32, p.y as f32, p.z as f32];
        if target.iter().any(|v| !v.is_finite()) {
            return Err(BoxMeshError::InvalidBox);
        }
    }
    let base = mesh.vertices.len();
    mesh.vertices.extend_from_slice(&vertices);
    for [a, b, c, d] in [
        [0, 3, 2, 1],
        [4, 5, 6, 7],
        [0, 4, 7, 3],
        [1, 2, 6, 5],
        [0, 1, 5, 4],
        [3, 7, 6, 2],
    ] {
        mesh.triangles.push([base + a, base + b, base + c]);
        mesh.triangles.push([base + a, base + c, base + d]);
    }
    Ok(())
}
