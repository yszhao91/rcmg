//! 精确剖视交线、闭环与剖面填充装配。

mod hatch;
mod intersection;
mod retained;

use alloc::vec::Vec;
use core::fmt::{Display, Formatter};

use rcmg_core::XYZ;
use rcmg_topo::BRepTopology;

use crate::{ConvexBRepError, ExactConvexSplitError, ExactFacePairIntersectionError};

use super::{
    DrawingLineKind, DrawingLineSource, DrawingLineVisibility, DrawingProjectedEdge,
    DrawingProjectedView, DrawingViewBounds,
};

/// 精确剖视生成参数。
#[derive(Debug, Clone, Copy)]
pub struct DrawingSectionOptions {
    /// 剖切平面上的一个点。
    pub origin: XYZ<f32>,
    /// 剖切平面法向，同时定义剖视观察方向。
    pub normal: XYZ<f32>,
    /// 期望的图纸向上方向。
    pub up_direction: XYZ<f32>,
    /// 模型单位到图纸单位的比例。
    pub scale: f32,
    /// 解析交线转二维折线时的模型空间弦高容差。
    pub chord_tolerance: f32,
    /// 面面对求交和闭环连接容差。
    pub geometric_tolerance: f32,
    /// 图纸单位中的剖面线间距。
    pub hatch_spacing: f32,
    /// 剖面线相对图纸横轴的弧度角。
    pub hatch_angle_radians: f32,
    /// 是否输出保留实体中的隐藏线。
    pub include_hidden: bool,
    /// 是否生成剖面填充。
    pub hatch_enabled: bool,
    /// 是否保留剖切平面的正侧实体。
    pub keep_positive: bool,
}

/// 精确剖视失败。
#[derive(Debug, Clone)]
pub enum DrawingSectionError {
    /// 剖视参数不满足有限性或几何约束。
    InvalidOptions(&'static str),
    /// 输入拓扑不满足剖切前置条件。
    InvalidTopology(&'static str),
    /// 无法由剖切定义建立有效平面。
    PlaneConstruction,
    /// 指定面的精确相交计算失败。
    Intersection {
        /// 发生失败的面在输入集合中的索引。
        face_index: usize,
        /// 精确面面对交错误。
        error: ExactFacePairIntersectionError,
    },
    /// 输入实体无法转换为凸边界表示。
    ConvexInput(ConvexBRepError),
    /// 凸实体精确分割失败。
    ConvexSplit(ExactConvexSplitError),
    /// 分割结果无法重建为合法凸边界表示。
    ConvexRebuild(ConvexBRepError),
    /// 保留部分向图纸平面的投影失败。
    RetainedProjection(super::DrawingProjectionError),
}

impl Display for DrawingSectionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InvalidOptions(message) => write!(formatter, "剖视参数无效: {message}"),
            Self::InvalidTopology(message) => write!(formatter, "剖视拓扑无效: {message}"),
            Self::PlaneConstruction => formatter.write_str("剖切平面参数域构造失败"),
            Self::Intersection { face_index, error } => {
                write!(formatter, "模型面 {face_index} 与剖切平面求交失败: {error}")
            }
            Self::ConvexInput(error) => write!(formatter, "剖视凸实体适配失败: {error}"),
            Self::ConvexSplit(error) => write!(formatter, "剖视半空间分割失败: {error}"),
            Self::ConvexRebuild(error) => write!(formatter, "剖视保留实体重建失败: {error}"),
            Self::RetainedProjection(error) => write!(formatter, "剖视保留实体投影失败: {error}"),
        }
    }
}

/// 生成带权威来源、闭环轮廓和剖面填充的精确剖视图。
pub fn project_exact_section_view(
    topology: &BRepTopology,
    options: DrawingSectionOptions,
) -> Result<DrawingProjectedView, DrawingSectionError> {
    let frame = intersection::validate_and_frame(topology, options)?;
    let boundaries = intersection::section_boundaries(topology, options, frame)?;
    let paths = boundaries.iter().map(|boundary| boundary.points.clone()).collect::<Vec<_>>();
    let loops = hatch::assemble_closed_loops(&paths, options.geometric_tolerance * options.scale);
    let hatch_segments = if options.hatch_enabled {
        hatch::generate_hatch(
            &loops,
            options.hatch_spacing,
            options.hatch_angle_radians,
            options.geometric_tolerance * options.scale,
        )
    } else {
        Vec::new()
    };
    let mut edges = retained::project_retained_geometry(topology, options)?;
    edges.extend(boundaries.into_iter().map(|boundary| DrawingProjectedEdge {
        source: DrawingLineSource::SectionFace(boundary.face_id),
        kind: DrawingLineKind::SectionBoundary,
        visibility: DrawingLineVisibility::Visible,
        points: boundary.points,
    }));
    edges.extend(hatch_segments.into_iter().map(|points| DrawingProjectedEdge {
        source: DrawingLineSource::Generated,
        kind: DrawingLineKind::Hatch,
        visibility: DrawingLineVisibility::Visible,
        points: points.into(),
    }));
    Ok(DrawingProjectedView { bounds: bounds(&edges), edges })
}

fn bounds(edges: &[DrawingProjectedEdge]) -> Option<DrawingViewBounds> {
    let first = *edges.first()?.points.first()?;
    let mut minimum = first;
    let mut maximum = first;
    for point in edges.iter().flat_map(|edge| &edge.points) {
        minimum[0] = minimum[0].min(point[0]);
        minimum[1] = minimum[1].min(point[1]);
        maximum[0] = maximum[0].max(point[0]);
        maximum[1] = maximum[1].max(point[1]);
    }
    Some(DrawingViewBounds { minimum, maximum })
}
