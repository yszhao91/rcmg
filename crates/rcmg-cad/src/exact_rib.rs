//! 折线肋的精确平面凸段 B-Rep 构造。

extern crate alloc;

use alloc::{format, string::String, vec, vec::Vec};
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

use crate::{
    ConvexBRepError, ConvexPlanarLoop, ExactConvexError, ExactConvexFace, ExactConvexSolid,
    ExactIntersectionError, ExactPlane, PlanarSplitError, RibParams, brep_from_convex_solid,
    rib::prepare_rib_geometry,
};

#[derive(Debug, Clone, PartialEq)]
/// 精确加强筋构造错误。
pub enum ExactRibError {
    /// 底层几何变换失败。
    Geometry(&'static str),
    /// 平面曲面或平面中性几何。
    Plane(ExactIntersectionError),
    /// 环子形状。
    Loop(PlanarSplitError),
    /// 实体子形状或结果元素。
    Solid(ExactConvexError),
    /// B-Rep 构造失败。
    Brep(ConvexBRepError),
}

impl fmt::Display for ExactRibError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Geometry(error) => formatter.write_str(error),
            Self::Plane(error) => write!(formatter, "精确肋平面失败: {error}"),
            Self::Loop(error) => write!(formatter, "精确肋凸环失败: {error}"),
            Self::Solid(error) => write!(formatter, "精确肋凸体失败: {error}"),
            Self::Brep(error) => write!(formatter, "精确肋 B-Rep 失败: {error}"),
        }
    }
}

/// 一段可参与精确并集的肋凸体。
#[derive(Debug, Clone)]
pub struct ExactRibSegment {
    /// 生成该结果的轮廓线段索引。
    pub segment_index: usize,
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
}

/// 使用与网格后端相同的偏移、斜接和拔模准备结果构造精确肋段。
pub fn build_exact_rib_segments(
    path: &[XYZ<f32>],
    params: &RibParams,
    tolerance: f32,
) -> Result<Vec<ExactRibSegment>, ExactRibError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(ExactRibError::Geometry("精确肋容差必须是有限正数"));
    }
    let prepared = prepare_rib_geometry(path, params).map_err(ExactRibError::Geometry)?;
    let mut output = Vec::with_capacity(prepared.segment_count);
    for segment_index in 0..prepared.segment_count {
        let next = (segment_index + 1) % prepared.points.len();
        let corners = corners(&prepared, params.height, segment_index, next);
        let faces = [
            [0, 3, 2],
            [0, 2, 1],
            [4, 5, 6],
            [4, 6, 7],
            [0, 4, 7],
            [0, 7, 3],
            [1, 2, 6],
            [1, 6, 5],
            [0, 1, 5],
            [0, 5, 4],
            [3, 7, 6],
            [3, 6, 2],
        ]
        .into_iter()
        .enumerate()
        .map(|(face_index, indices)| {
            face(
                &corners,
                indices,
                format!("rib_segment_{segment_index}_face_{face_index}"),
                tolerance,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
        let solid = ExactConvexSolid::new(faces, tolerance).map_err(ExactRibError::Solid)?;
        let topology = brep_from_convex_solid(&solid, tolerance)
            .map_err(ExactRibError::Brep)?
            .topology;
        output.push(ExactRibSegment {
            segment_index,
            topology,
        });
    }
    Ok(output)
}

fn corners(
    prepared: &crate::rib::PreparedRibGeometry,
    height: f32,
    start: usize,
    end: usize,
) -> [XYZ<f32>; 8] {
    let corner = |index: usize, level: f32, offset: f32| {
        prepared.points[index] + prepared.direction * level + prepared.joint_widths[index] * offset
    };
    [
        corner(start, 0.0, prepared.base_left),
        corner(start, 0.0, prepared.base_right),
        corner(start, height, prepared.top_right),
        corner(start, height, prepared.top_left),
        corner(end, 0.0, prepared.base_left),
        corner(end, 0.0, prepared.base_right),
        corner(end, height, prepared.top_right),
        corner(end, height, prepared.top_left),
    ]
}

fn face(
    corners: &[XYZ<f32>; 8],
    indices: [usize; 3],
    source_name: String,
    tolerance: f32,
) -> Result<ExactConvexFace, ExactRibError> {
    let vertices = indices.map(|index| corners[index]).to_vec();
    let plane = ExactPlane::from_frame(
        vertices[0],
        vertices[1] - vertices[0],
        vertices[2] - vertices[0],
        tolerance,
    )
    .map_err(ExactRibError::Plane)?;
    let boundary =
        ConvexPlanarLoop::new(vertices, plane, tolerance).map_err(ExactRibError::Loop)?;
    Ok(ExactConvexFace {
        source_names: vec![source_name],
        boundary,
    })
}
