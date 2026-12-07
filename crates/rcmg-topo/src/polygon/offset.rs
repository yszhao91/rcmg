//! 正规化材料，构造连续等距轮廓，再按Positive绕数裁剪；不复制相交内核。
use super::{offset_types::*, overlay, types::*};
use crate::BooleanOp;
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_curve::offset::stroke::{
    StrokeError, StrokeGeometry, StrokeOptions, offset_contour_pieces_with, stroke_pieces_with,
};
use rcmg_geometry::Polygon2;

/// 闭合直边材料偏移。正值外扩/孔缩小，负值内缩/孔扩大，零为原材料正规化。
/// 自交先按subject_fill消解；支持孔消失、区域分裂/合并和空结果。
/// 圆连接是有限弦高离散，非解析曲线/B-Rep等距证明。cap仅对笔划生效。
pub fn offset_polygons(
    input: &[Polygon2<f64>],
    distance_m: f64,
    stroke: StrokeOptions,
    options: PolygonOptions,
) -> Result<PolygonOffsetResult, PolygonError> {
    offset_polygons_with(input, distance_m, stroke, options, |_| true)
}
/// 同一偏移的可取消入口；回调工作数跨所有阶段单调累计。
pub fn offset_polygons_with(
    input: &[Polygon2<f64>],
    distance_m: f64,
    stroke: StrokeOptions,
    options: PolygonOptions,
    control: impl FnMut(usize) -> bool,
) -> Result<PolygonOffsetResult, PolygonError> {
    if !distance_m.is_finite() {
        return Err(PolygonError::InvalidInput);
    }
    let mut work = Work::new(options, control)?;
    let normalized = overlay::run(
        input,
        &[],
        BooleanOp::Union,
        options.max_input_vertices,
        &mut work,
    )?;
    if distance_m == 0. {
        return Ok(PolygonOffsetResult {
            polygons: normalized.clone(),
            normalized_input: normalized,
            generated: Vec::new(),
        });
    }
    let contours = normalized.contours();
    let paths: Vec<_> = contours.iter().map(|p| p.vertices.as_slice()).collect();
    let generated = generate(&paths, GenerateMode::Offset(distance_m), stroke, &mut work)?;
    work.options.clip_fill = PolygonFillRule::Positive;
    let rings: Vec<_> = generated.iter().map(|g| g.piece.polygon.clone()).collect();
    let polygons = overlay::run(
        &[],
        &rings,
        BooleanOp::Union,
        options.max_intermediate_records,
        &mut work,
    )?;
    Ok(PolygonOffsetResult {
        polygons,
        normalized_input: normalized,
        generated,
    })
}
/// 开放/闭线笔划。half_width_m为正半宽；closed=true生成环带，而非填充材料。
/// 所有路径取生成片并集，重叠/自交不重复累加面积。无非零段的路径为空。
pub fn stroke_polylines(
    paths: &[&[XY<f64>]],
    closed: bool,
    half_width_m: f64,
    stroke: StrokeOptions,
    options: PolygonOptions,
) -> Result<PolygonOffsetResult, PolygonError> {
    stroke_polylines_with(paths, closed, half_width_m, stroke, options, |_| true)
}
/// 同一笔划的可取消入口；预算或取消均不返回半成品。
pub fn stroke_polylines_with(
    paths: &[&[XY<f64>]],
    closed: bool,
    half_width_m: f64,
    stroke: StrokeOptions,
    options: PolygonOptions,
    control: impl FnMut(usize) -> bool,
) -> Result<PolygonOffsetResult, PolygonError> {
    let mut work = Work::new(options, control)?;
    let input_count = paths.iter().try_fold(0usize, |n, p| {
        n.checked_add(p.len()).ok_or(PolygonError::BudgetExceeded)
    })?;
    if input_count > options.max_input_vertices {
        return Err(PolygonError::BudgetExceeded);
    }
    work.capacity(paths.len().max(input_count))?;
    let generated = generate(
        paths,
        GenerateMode::Stroke {
            closed,
            width: half_width_m,
        },
        stroke,
        &mut work,
    )?;
    let rings: Vec<_> = generated.iter().map(|g| g.piece.polygon.clone()).collect();
    work.options.clip_fill = PolygonFillRule::Positive;
    let polygons = overlay::run(
        &[],
        &rings,
        BooleanOp::Union,
        options.max_intermediate_records,
        &mut work,
    )?;
    Ok(PolygonOffsetResult {
        polygons,
        normalized_input: PolygonSet::default(),
        generated,
    })
}
fn generate(
    paths: &[&[XY<f64>]],
    mode: GenerateMode,
    stroke: StrokeOptions,
    work: &mut Work<impl FnMut(usize) -> bool>,
) -> Result<Vec<PolygonStrokePiece>, PolygonError> {
    let mut generated = Vec::new();
    let mut count = 0usize;
    let generation_start = work.count;
    // 空路径集也校验宽度和选项，不通过绕开构造得到假成功。
    if paths.is_empty() {
        mode.run(&[], stroke, |_| true).map_err(map_error)?;
    }
    for (path, points) in paths.iter().enumerate() {
        let options = StrokeOptions {
            max_generated_vertices: stroke
                .max_generated_vertices
                .min(work.options.max_intermediate_records)
                .saturating_sub(count),
            max_work: stroke
                .max_work
                .saturating_sub(work.count - generation_start)
                .min(work.options.max_work.saturating_sub(work.count)),
            ..stroke
        };
        let mut previous = 0;
        let mut failure = None;
        let result = mode.run(points, options, |n| {
            let delta = n - previous;
            previous = n;
            if let Err(e) = work.add(delta) {
                failure = Some(e);
                false
            } else {
                true
            }
        });
        if let Some(e) = failure {
            return Err(e);
        }
        for piece in result.map_err(map_error)?.pieces {
            count = count
                .checked_add(piece.polygon.vertices.len())
                .ok_or(PolygonError::BudgetExceeded)?;
            generated.push(PolygonStrokePiece { path, piece });
        }
    }
    Ok(generated)
}
#[derive(Clone, Copy)]
enum GenerateMode {
    Offset(f64),
    Stroke { closed: bool, width: f64 },
}
impl GenerateMode {
    fn run(
        self,
        points: &[XY<f64>],
        options: StrokeOptions,
        control: impl FnMut(usize) -> bool,
    ) -> Result<StrokeGeometry, StrokeError> {
        match self {
            Self::Offset(distance) => {
                offset_contour_pieces_with(points, distance, options, control)
            }
            Self::Stroke { closed, width } => {
                stroke_pieces_with(points, closed, width, options, control)
            }
        }
    }
}
fn map_error(error: StrokeError) -> PolygonError {
    match error {
        StrokeError::InvalidInput => PolygonError::InvalidInput,
        StrokeError::BudgetExceeded => PolygonError::BudgetExceeded,
        StrokeError::NumericResolution => PolygonError::NumericResolution,
        StrokeError::Cancelled => PolygonError::Cancelled,
    }
}
