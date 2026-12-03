//! 保持三角拓扑的刚体实例、镜像和复合多实体生成。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 单个网格实例的空间变换。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MeshInstanceTransform {
    /// 不改变源网格。
    Identity,
    /// 平移实例。
    Translation(XYZ<f32>),
    /// 绕任意轴旋转实例。
    Rotation {
        /// 旋转轴经过的原点。
        origin: XYZ<f32>,
        /// 旋转轴方向。
        axis: XYZ<f32>,
        /// 按右手定则定义的旋转角，单位为弧度。
        angle_radians: f32,
    },
    /// 关于任意平面镜像实例。
    MirrorPlane {
        /// 镜像平面经过的原点。
        origin: XYZ<f32>,
        /// 镜像平面法向。
        normal: XYZ<f32>,
    },
}

/// 一组实例合并后的复合三角网格。
#[derive(Debug, Clone, PartialEq)]
pub struct MeshInstanceResult {
    /// 所有实例顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 保持外向绕序的所有实例三角形。
    pub faces: Vec<[usize; 3]>,
    /// 每个实例在输出面数组中的半开区间。
    pub face_ranges: Vec<(usize, usize)>,
}

/// 对完整网格应用一组实例变换，镜像实例会自动反转三角绕序。
pub fn instance_mesh(
    vertices: &[XYZ<f32>], faces: &[[usize; 3]], transforms: &[MeshInstanceTransform],
) -> Result<MeshInstanceResult, &'static str> {
    if vertices.is_empty() || faces.is_empty() || transforms.is_empty() || faces.iter().flatten().any(|index| *index >= vertices.len()) {
        return Err("实例化输入网格或变换为空/无效");
    }
    let mut output_vertices = Vec::with_capacity(vertices.len() * transforms.len());
    let mut output_faces = Vec::with_capacity(faces.len() * transforms.len());
    let mut face_ranges = Vec::with_capacity(transforms.len());
    for transform in transforms {
        validate_transform(*transform)?;
        let vertex_offset = output_vertices.len(); let face_start = output_faces.len();
        output_vertices.extend(vertices.iter().map(|point| transform_point(*point, *transform)));
        let mirrored = matches!(transform, MeshInstanceTransform::MirrorPlane { .. });
        output_faces.extend(faces.iter().map(|face| {
            let mut output = face.map(|index| index + vertex_offset); if mirrored { output.swap(1, 2); } output
        }));
        face_ranges.push((face_start, output_faces.len()));
    }
    Ok(MeshInstanceResult { vertices: output_vertices, faces: output_faces, face_ranges })
}

fn validate_transform(transform: MeshInstanceTransform) -> Result<(), &'static str> {
    let finite = |value: XYZ<f32>| [value.x, value.y, value.z].into_iter().all(f32::is_finite);
    match transform {
        MeshInstanceTransform::Identity => Ok(()),
        MeshInstanceTransform::Translation(value) if finite(value) => Ok(()),
        MeshInstanceTransform::Rotation { origin, axis, angle_radians } if finite(origin) && finite(axis) && angle_radians.is_finite() && dot(axis, axis) > 1.0e-12 => Ok(()),
        MeshInstanceTransform::MirrorPlane { origin, normal } if finite(origin) && finite(normal) && dot(normal, normal) > 1.0e-12 => Ok(()),
        _ => Err("实例变换包含无效向量或角度"),
    }
}
fn transform_point(point: XYZ<f32>, transform: MeshInstanceTransform) -> XYZ<f32> {
    match transform {
        MeshInstanceTransform::Identity => point,
        MeshInstanceTransform::Translation(offset) => point + offset,
        MeshInstanceTransform::Rotation { origin, axis, angle_radians } => origin + rotate(point - origin, unit(axis), angle_radians),
        MeshInstanceTransform::MirrorPlane { origin, normal } => { let normal = unit(normal); point - normal * (2.0 * dot(point - origin, normal)) }
    }
}
fn rotate(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> { value * angle.cos() + cross(axis, value) * angle.sin() + axis * dot(axis, value) * (1.0 - angle.cos()) }
fn unit(value: XYZ<f32>) -> XYZ<f32> { value * (1.0 / dot(value, value).sqrt()) }
fn dot(left: XYZ<f32>, right: XYZ<f32>) -> f32 { left.x * right.x + left.y * right.y + left.z * right.z }
fn cross(left: XYZ<f32>, right: XYZ<f32>) -> XYZ<f32> { XYZ::new(left.y * right.z - left.z * right.y, left.z * right.x - left.x * right.z, left.x * right.y - left.y * right.x) }
