//! 折弯释放槽的制造级二维布局。
//!
//! 坐标约定：X 沿折弯轴从起端指向末端，Y 从固定侧切线指向移动侧切线。

use core::fmt;

use crate::sheet_metal::{BendReliefKind, SheetMetalRule};

const TOLERANCE: f32 = 1.0e-6;
const ARC_SEGMENTS: usize = 12;

/// 释放槽位于折弯轴的哪一端。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendReliefEnd {
    #[doc = "折弯轴参数区间的起始端。"] Start,
    #[doc = "折弯轴参数区间的结束端。"] End,
}

/// 单个端部释放槽的闭合二维切除轮廓。
#[derive(Debug, Clone, PartialEq)]
pub struct BendReliefProfile {
    #[doc = "卸料轮廓的稳定来源名称。"] pub source_name: String,
    #[doc = "卸料轮廓所在的折弯端部。"] pub end: BendReliefEnd,
    #[doc = "钣金规则选定的卸料槽类型。"] pub kind: BendReliefKind,
    #[doc = "局部轴向-横向平面中的闭合边界。"] pub boundary: Vec<[f32; 2]>,
    #[doc = "轮廓覆盖的轴向参数区间。"] pub axis_range: [f32; 2],
    #[doc = "轮廓覆盖的横向参数区间。"] pub transverse_range: [f32; 2],
}

/// 一条折弯所需的释放槽计算输入。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BendReliefInput {
    /// 材料与折弯轴相交的有效起止坐标。
    pub bend_span: [f32; 2],
    /// 固定侧切线与移动侧切线的 Y 坐标。
    pub bend_zone: [f32; 2],
    #[doc = "确定卸料槽尺寸与类型的钣金规则。"] pub rule: SheetMetalRule,
}

/// 两端释放槽及中部仍可生成连续圆柱折弯带的轴向范围。
#[derive(Debug, Clone, PartialEq)]
pub struct BendReliefLayout {
    #[doc = "需要从材料中移除的端部卸料轮廓。"] pub profiles: Vec<BendReliefProfile>,
    #[doc = "施加卸料槽后保留的有效轴向区间。"] pub retained_axis_range: [f32; 2],
    #[doc = "原始折弯轴的参数区间。"] pub bend_span: [f32; 2],
    #[doc = "折弯带在横向上的参数区间。"] pub bend_zone: [f32; 2],
}

/// 释放槽布局错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BendReliefError {
    #[doc = "钣金规则未通过有效性校验。"] InvalidRule,
    #[doc = "折弯轴参数区间无效或过短。"] InvalidSpan,
    #[doc = "折弯带横向区间无效或退化。"] InvalidZone,
    #[doc = "两端卸料槽发生重叠并耗尽保留区。"] ReliefOverlap,
    #[doc = "长圆形卸料槽长度不足以容纳端部圆弧。"] ObroundTooShort,
}

impl fmt::Display for BendReliefError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidRule => "钣金释放槽规则无效",
            Self::InvalidSpan => "折弯轴有效跨度无效",
            Self::InvalidZone => "折弯带横向范围无效",
            Self::ReliefOverlap => "两端释放槽和最小制造间隙吃掉了全部折弯跨度",
            Self::ObroundTooShort => "圆端释放槽总长度必须不小于槽宽",
        })
    }
}

impl std::error::Error for BendReliefError {}

/// 计算两端释放槽。`None` 保留完整折弯跨度且不产生切除轮廓。
pub fn calculate_bend_reliefs(
    input: BendReliefInput,
) -> Result<BendReliefLayout, BendReliefError> {
    input.rule.validate().map_err(|_| BendReliefError::InvalidRule)?;
    let [span_start, span_end] = input.bend_span;
    let [zone_start, zone_end] = input.bend_zone;
    if !ordered(span_start, span_end) {
        return Err(BendReliefError::InvalidSpan);
    }
    if !ordered(zone_start, zone_end) {
        return Err(BendReliefError::InvalidZone);
    }
    if input.rule.relief_kind == BendReliefKind::None {
        return Ok(BendReliefLayout {
            profiles: Vec::new(),
            retained_axis_range: input.bend_span,
            bend_span: input.bend_span,
            bend_zone: input.bend_zone,
        });
    }
    let width = input.rule.relief_width;
    let depth = input.rule.relief_depth;
    let retained = [
        span_start + width + input.rule.minimum_gap,
        span_end - width - input.rule.minimum_gap,
    ];
    if retained[1] - retained[0] <= TOLERANCE {
        return Err(BendReliefError::ReliefOverlap);
    }
    let transverse = [zone_start - depth, zone_end + depth];
    if input.rule.relief_kind == BendReliefKind::Obround
        && transverse[1] - transverse[0] < width - TOLERANCE
    {
        return Err(BendReliefError::ObroundTooShort);
    }
    let start_range = [span_start, span_start + width];
    let end_range = [span_end - width, span_end];
    Ok(BendReliefLayout {
        profiles: vec![
            profile(BendReliefEnd::Start, input.rule.relief_kind, start_range, transverse),
            profile(BendReliefEnd::End, input.rule.relief_kind, end_range, transverse),
        ],
        retained_axis_range: retained,
        bend_span: input.bend_span,
        bend_zone: input.bend_zone,
    })
}

fn profile(
    end: BendReliefEnd,
    kind: BendReliefKind,
    axis: [f32; 2],
    transverse: [f32; 2],
) -> BendReliefProfile {
    let boundary = match kind {
        BendReliefKind::Rectangular => rectangle(axis, transverse),
        BendReliefKind::Obround => obround_open_to_edge(end, axis, transverse),
        BendReliefKind::Tear => tear(end, axis, transverse),
        BendReliefKind::None => Vec::new(),
    };
    BendReliefProfile {
        source_name: match end {
            BendReliefEnd::Start => "relief/start".to_string(),
            BendReliefEnd::End => "relief/end".to_string(),
        },
        end,
        kind,
        boundary,
        axis_range: axis,
        transverse_range: transverse,
    }
}

fn rectangle(axis: [f32; 2], transverse: [f32; 2]) -> Vec<[f32; 2]> {
    vec![
        [axis[0], transverse[0]],
        [axis[1], transverse[0]],
        [axis[1], transverse[1]],
        [axis[0], transverse[1]],
    ]
}

fn obround_open_to_edge(
    end: BendReliefEnd,
    axis: [f32; 2],
    transverse: [f32; 2],
) -> Vec<[f32; 2]> {
    let width = axis[1] - axis[0];
    let radius = width * 0.5;
    let edge_x = axis[0];
    let inner_x = axis[1];
    let center_x = (edge_x + inner_x) * 0.5;
    let low_center = transverse[0] + radius;
    let high_center = transverse[1] - radius;
    let mut points = Vec::with_capacity(ARC_SEGMENTS * 2 + 4);
    for index in 0..=ARC_SEGMENTS {
        let angle = core::f32::consts::PI
            + core::f32::consts::PI * index as f32 / ARC_SEGMENTS as f32;
        points.push([center_x + radius * angle.cos(), low_center + radius * angle.sin()]);
    }
    for index in 0..=ARC_SEGMENTS {
        let angle = core::f32::consts::PI * index as f32 / ARC_SEGMENTS as f32;
        points.push([center_x + radius * angle.cos(), high_center + radius * angle.sin()]);
    }
    if end == BendReliefEnd::End {
        let mirror = axis[0] + axis[1];
        for point in &mut points { point[0] = mirror - point[0]; }
        points.reverse();
    }
    points
}

fn tear(end: BendReliefEnd, axis: [f32; 2], transverse: [f32; 2]) -> Vec<[f32; 2]> {
    let edge = match end { BendReliefEnd::Start => axis[0], BendReliefEnd::End => axis[1] };
    let inner = match end { BendReliefEnd::Start => axis[1], BendReliefEnd::End => axis[0] };
    vec![
        [edge, transverse[0]],
        [inner, transverse[0] + (transverse[1] - transverse[0]) * 0.25],
        [inner, transverse[1] - (transverse[1] - transverse[0]) * 0.25],
        [edge, transverse[1]],
    ]
}

fn ordered(start: f32, end: f32) -> bool {
    start.is_finite() && end.is_finite() && end - start > TOLERANCE
}
