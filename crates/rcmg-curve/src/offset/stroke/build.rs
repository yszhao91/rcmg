use super::{outline::Builder, types::*};
use alloc::vec::Vec;
use rcmg_core::XY;

/// 生成开放/闭线的有向笔划轮廓，半宽为有限正值m。连续重复点忽略但保原索引。
/// 没有非零段的路径为空；闭线输出左右两条有向轮廓，不表示填充材料外扩。
/// 轮廓可自交，必须由Topo按Positive绕数裁剪，不能直接当净材料。
pub fn stroke_pieces(
    points: &[XY<f64>],
    closed: bool,
    half_width_m: f64,
    options: StrokeOptions,
) -> Result<StrokeGeometry, StrokeError> {
    stroke_pieces_with(points, closed, half_width_m, options, |_| true)
}
/// 同一笔划构造的累计工作/取消入口；失败不返回部分轮廓。
pub fn stroke_pieces_with(
    points: &[XY<f64>],
    closed: bool,
    half_width_m: f64,
    options: StrokeOptions,
    control: impl FnMut(usize) -> bool,
) -> Result<StrokeGeometry, StrokeError> {
    if !half_width_m.is_finite() || half_width_m <= 0. {
        return Err(StrokeError::InvalidInput);
    }
    build(points, closed, half_width_m, true, options, control)
}
/// 闭合路径单侧有向偏移轮廓；正距沿右法向，负距沿左法向，单位m。
/// 不替调用者消解自交、统一方向或判断材料；Topo先正规化再按Positive裁剪。
pub fn offset_contour_pieces_with(
    points: &[XY<f64>],
    distance_m: f64,
    options: StrokeOptions,
    control: impl FnMut(usize) -> bool,
) -> Result<StrokeGeometry, StrokeError> {
    if !distance_m.is_finite() || distance_m == 0. {
        return Err(StrokeError::InvalidInput);
    }
    build(points, true, distance_m, false, options, control)
}
fn build(
    points: &[XY<f64>],
    closed: bool,
    distance: f64,
    stroke: bool,
    options: StrokeOptions,
    control: impl FnMut(usize) -> bool,
) -> Result<StrokeGeometry, StrokeError> {
    let origin = points.first().copied().unwrap_or(XY::new(0., 0.));
    let mut builder = Builder::new(origin, distance.abs(), options, control)?;
    if points.len() > options.max_input_vertices {
        return Err(StrokeError::BudgetExceeded);
    }
    let mut sections = Vec::new();
    let mut previous = None;
    for (index, &point) in points.iter().enumerate() {
        builder.charge(1)?;
        if !finite(point) {
            return Err(StrokeError::InvalidInput);
        }
        let point = point - origin;
        if !finite(point) {
            return Err(StrokeError::NumericResolution);
        }
        if let Some((i, last)) = previous
            && last != point
        {
            sections.push(Section::new(i, index, last, point, distance.abs())?);
        }
        previous = Some((index, point));
    }
    if closed
        && let Some((i, last)) = previous
        && last != XY::new(0., 0.)
    {
        sections.push(Section::new(i, 0, last, XY::new(0., 0.), distance.abs())?);
    }
    if sections.is_empty() {
        return Ok(StrokeGeometry {
            pieces: Vec::new(),
            work_units: builder.work,
        });
    }
    let first = sections[0];
    let last = sections[sections.len() - 1];
    if closed {
        let mut incoming = last;
        for &outgoing in &sections {
            builder.corner(incoming, outgoing, distance)?;
            incoming = outgoing;
        }
        builder.finish()?;
        if stroke {
            let mut incoming = first.reversed();
            for outgoing in sections.iter().rev().map(Section::reversed) {
                builder.corner(incoming, outgoing, distance)?;
                incoming = outgoing;
            }
            builder.finish()?;
        }
    } else {
        builder.append(first.right_a, StrokePieceSource::Cap(0))?;
        for pair in sections.windows(2) {
            builder.corner(pair[0], pair[1], distance)?;
        }
        builder.append(last.right_b, StrokePieceSource::Edge(last.index))?;
        builder.cap(
            last.b,
            last.direction,
            last.right_b,
            last.left_b,
            points.len() - 1,
        )?;
        for pair in sections.windows(2).rev() {
            builder.corner(pair[1].reversed(), pair[0].reversed(), distance)?;
        }
        builder.append(first.left_a, StrokePieceSource::Edge(first.index))?;
        builder.cap(
            first.a,
            first.direction * -1.,
            first.left_a,
            first.right_a,
            0,
        )?;
        builder.finish()?;
    }
    Ok(StrokeGeometry {
        pieces: builder.pieces,
        work_units: builder.work,
    })
}
pub(super) fn finite(p: XY<f64>) -> bool {
    p.x.is_finite() && p.y.is_finite()
}
fn unit(d: XY<f64>) -> Result<XY<f64>, StrokeError> {
    let scale = d.x.abs().max(d.y.abs());
    if !scale.is_finite() || scale == 0. {
        return Err(StrokeError::NumericResolution);
    }
    let d = d / scale;
    Ok(d / rcmg_traits::DifferentiableScalar::sqrt(d.x * d.x + d.y * d.y))
}
#[derive(Clone, Copy)]
pub(super) struct Section {
    pub index: usize,
    pub start_vertex: usize,
    pub end_vertex: usize,
    pub a: XY<f64>,
    pub b: XY<f64>,
    pub direction: XY<f64>,
    pub length: f64,
    pub left_a: XY<f64>,
    pub left_b: XY<f64>,
    pub right_a: XY<f64>,
    pub right_b: XY<f64>,
}
impl Section {
    pub(super) fn new(
        index: usize,
        end_vertex: usize,
        a: XY<f64>,
        b: XY<f64>,
        radius: f64,
    ) -> Result<Self, StrokeError> {
        let direction = unit(b - a)?;
        let length = rcmg_scalar::Root::hypot(b.x - a.x, b.y - a.y);
        if !length.is_finite() {
            return Err(StrokeError::NumericResolution);
        }
        let n = XY::new(-direction.y, direction.x) * radius;
        let left_a = a + n;
        let left_b = b + n;
        let right_a = a - n;
        let right_b = b - n;
        // 宽度小于端点处浮点分辨率时拒绝，不能去重后把等宽描边静默变成尖三角。
        if ![left_a, left_b, right_a, right_b].into_iter().all(finite)
            || left_a == right_a
            || left_b == right_b
        {
            return Err(StrokeError::NumericResolution);
        }
        Ok(Self {
            index,
            start_vertex: index,
            end_vertex,
            a,
            b,
            direction,
            length,
            left_a,
            left_b,
            right_a,
            right_b,
        })
    }
    fn reversed(&self) -> Self {
        Self {
            index: self.index,
            start_vertex: self.end_vertex,
            end_vertex: self.start_vertex,
            a: self.b,
            b: self.a,
            direction: self.direction * -1.,
            length: self.length,
            left_a: self.right_b,
            left_b: self.right_a,
            right_a: self.left_b,
            right_b: self.left_a,
        }
    }
}
