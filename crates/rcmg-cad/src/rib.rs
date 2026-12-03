//! 三维折线驱动的封闭实体筋生成。

extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 筋厚度相对中心曲线的分配方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RibSide {
    /// 厚度在路径两侧平均分配。
    Symmetric,
    /// 厚度仅分配到路径左侧。
    Left,
    /// 厚度仅分配到路径右侧。
    Right,
}

/// 单条筋的几何参数。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RibParams {
    /// 基部总厚度。
    pub thickness: f32,
    /// 沿拉伸方向的高度。
    pub height: f32,
    /// 筋拉伸方向，同时作为路径平面法向。
    pub direction: XYZ<f32>,
    /// 正拔模角使筋顶部变窄。
    pub draft_angle_radians: f32,
    /// 厚度分配方式。
    pub side: RibSide,
    /// 路径是否闭合。
    pub closed: bool,
}

/// 封闭筋实体。
#[derive(Debug, Clone, PartialEq)]
pub struct RibSolid {
    /// 筋实体顶点。
    pub vertices: Vec<XYZ<f32>>,
    /// 外向定向三角形。
    pub faces: Vec<[usize; 3]>,
}

/// 网格与精确 B-Rep 后端共享的肋几何准备结果。
#[derive(Debug, Clone)]
pub(crate) struct PreparedRibGeometry {
    pub(crate) points: Vec<XYZ<f32>>,
    pub(crate) direction: XYZ<f32>,
    pub(crate) joint_widths: Vec<XYZ<f32>>,
    pub(crate) segment_count: usize,
    pub(crate) base_left: f32,
    pub(crate) base_right: f32,
    pub(crate) top_left: f32,
    pub(crate) top_right: f32,
}

/// 从共面三维折线生成可参与布尔运算的封闭筋实体。
pub fn build_rib(path: &[XYZ<f32>], params: &RibParams) -> Result<RibSolid, &'static str> {
    let prepared = prepare_rib_geometry(path, params)?;
    let mut vertices = Vec::with_capacity(prepared.points.len() * 4);
    for (index, point) in prepared.points.iter().copied().enumerate() {
        let width = prepared.joint_widths[index];
        for (level, offset) in [
            (0.0, prepared.base_left),
            (0.0, prepared.base_right),
            (params.height, prepared.top_left),
            (params.height, prepared.top_right),
        ] {
            vertices.push(point + prepared.direction * level + width * offset);
        }
    }
    let mut faces = Vec::new();
    for segment in 0..prepared.segment_count {
        let next = (segment + 1) % prepared.points.len();
        let a = segment * 4;
        let b = next * 4;
        let outward_left = (prepared.joint_widths[segment] + prepared.joint_widths[next]) * -1.0;
        quad(&mut faces, &vertices, [a, a + 2, b + 2, b], outward_left);
        quad(
            &mut faces,
            &vertices,
            [a + 1, b + 1, b + 3, a + 3],
            outward_left * -1.0,
        );
        quad(
            &mut faces,
            &vertices,
            [a + 2, a + 3, b + 3, b + 2],
            prepared.direction,
        );
        quad(
            &mut faces,
            &vertices,
            [a, b, b + 1, a + 1],
            prepared.direction * -1.0,
        );
    }
    if !params.closed {
        let start_tangent = unit(prepared.points[1] - prepared.points[0]).ok_or("筋起点退化")?;
        let last = vertices.len() - 4;
        quad(&mut faces, &vertices, [0, 1, 3, 2], start_tangent * -1.0);
        let end_tangent = unit(
            prepared.points[prepared.points.len() - 1] - prepared.points[prepared.points.len() - 2],
        )
        .ok_or("筋终点退化")?;
        quad(
            &mut faces,
            &vertices,
            [last, last + 2, last + 3, last + 1],
            end_tangent,
        );
    }
    Ok(RibSolid { vertices, faces })
}

pub(crate) fn prepare_rib_geometry(
    path: &[XYZ<f32>],
    params: &RibParams,
) -> Result<PreparedRibGeometry, &'static str> {
    if path.len() < if params.closed { 3 } else { 2 }
        || !params.thickness.is_finite()
        || !params.height.is_finite()
        || params.thickness <= 1.0e-6
        || params.height <= 1.0e-6
        || !params.draft_angle_radians.is_finite()
        || params.draft_angle_radians.abs() >= 45.0_f32.to_radians()
    {
        return Err("筋路径、厚度、高度或拔模角无效");
    }
    let direction = unit(params.direction).ok_or("筋方向不能为零")?;
    let mut points = Vec::new();
    for point in path {
        if points
            .last()
            .is_none_or(|last| distance2(*last, *point) > 1.0e-12)
        {
            points.push(*point);
        }
    }
    if points.len() < if params.closed { 3 } else { 2 } {
        return Err("筋路径退化");
    }
    let segment_count = if params.closed {
        points.len()
    } else {
        points.len() - 1
    };
    let mut widths = Vec::with_capacity(segment_count);
    for segment in 0..segment_count {
        let next = (segment + 1) % points.len();
        let tangent = unit(points[next] - points[segment]).ok_or("筋路径包含零长段")?;
        widths.push(unit(cross(direction, tangent)).ok_or("筋路径平行于拉伸方向")?);
    }
    let (base_left, base_right) = offsets(params.thickness, params.side);
    let taper = params.height * params.draft_angle_radians.tan();
    let top_left = taper_offset(base_left, taper);
    let top_right = taper_offset(base_right, taper);
    if top_right - top_left <= 1.0e-6 {
        return Err("筋拔模角导致顶部厚度退化");
    }
    let joint_widths = (0..points.len())
        .map(|index| joint_width(&widths, index, params.closed))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PreparedRibGeometry {
        points,
        direction,
        joint_widths,
        segment_count,
        base_left,
        base_right,
        top_left,
        top_right,
    })
}

fn offsets(thickness: f32, side: RibSide) -> (f32, f32) {
    match side {
        RibSide::Symmetric => (-thickness * 0.5, thickness * 0.5),
        RibSide::Left => (-thickness, 0.0),
        RibSide::Right => (0.0, thickness),
    }
}

fn taper_offset(offset: f32, taper: f32) -> f32 {
    if offset < 0.0 {
        (offset + taper).min(0.0)
    } else {
        (offset - taper).max(0.0)
    }
}

fn joint_width(widths: &[XYZ<f32>], index: usize, closed: bool) -> Result<XYZ<f32>, &'static str> {
    if !closed && index == 0 {
        return Ok(widths[0]);
    }
    if !closed && index == widths.len() {
        return Ok(widths[widths.len() - 1]);
    }
    let previous = if index == 0 {
        widths.len() - 1
    } else {
        index - 1
    };
    let next = index % widths.len();
    let bisector = unit(widths[previous] + widths[next]).unwrap_or(widths[next]);
    let scale = dot(bisector, widths[next]).abs();
    if scale <= 0.15 {
        return Err("筋路径拐角过尖，斜接退化");
    }
    Ok(bisector * (1.0 / scale))
}

fn quad(faces: &mut Vec<[usize; 3]>, vertices: &[XYZ<f32>], quad: [usize; 4], desired: XYZ<f32>) {
    faces.push(orient([quad[0], quad[1], quad[2]], vertices, desired));
    faces.push(orient([quad[0], quad[2], quad[3]], vertices, desired));
}

fn orient(mut face: [usize; 3], vertices: &[XYZ<f32>], desired: XYZ<f32>) -> [usize; 3] {
    if dot(
        cross(
            vertices[face[1]] - vertices[face[0]],
            vertices[face[2]] - vertices[face[0]],
        ),
        desired,
    ) < 0.0
    {
        face.swap(1, 2);
    }
    face
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = dot(value, value).sqrt();
    (length > 1.0e-8).then(|| value * (1.0 / length))
}

fn dot(left: XYZ<f32>, right: XYZ<f32>) -> f32 {
    left.x * right.x + left.y * right.y + left.z * right.z
}

fn cross(left: XYZ<f32>, right: XYZ<f32>) -> XYZ<f32> {
    XYZ::new(
        left.y * right.z - left.z * right.y,
        left.z * right.x - left.x * right.z,
        left.x * right.y - left.y * right.x,
    )
}

fn distance2(left: XYZ<f32>, right: XYZ<f32>) -> f32 {
    dot(left - right, left - right)
}
