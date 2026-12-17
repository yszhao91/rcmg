//! Clipper2的连续偏移轮廓构造：外角连接、内角负绕数补片和最终Positive裁剪。
use super::{build::Section, outline::Builder, types::*};
use rcmg_core::XY;
use rcmg_geometry::{PredicateSign, orient2d_sign};
impl OffsetJoin {
    /// 根据入、出两条单位方向的点积（无量纲）求实际外角样式。
    /// 非法尖长比、非有限角度或方向折返均不构成可报告的连接。
    pub fn effective(self, cos_turn: f64) -> Result<Self, StrokeError> {
        if !cos_turn.is_finite() || cos_turn <= -1. || cos_turn > 1. {
            return Err(StrokeError::InvalidInput);
        }
        if let Self::Miter { limit } = self {
            if !limit.is_finite() || limit < 1. {
                return Err(StrokeError::InvalidInput);
            }
            if rcmg_traits::DifferentiableScalar::sqrt(2. / (1. + cos_turn)) > limit {
                return Ok(Self::Square);
            }
        }
        Ok(self)
    }
}
impl<F: FnMut(usize) -> bool> Builder<F> {
    pub fn corner(
        &mut self,
        incoming: Section,
        outgoing: Section,
        distance: f64,
    ) -> Result<(), StrokeError> {
        self.emit_join(incoming, outgoing, distance, false)
    }

    fn emit_join(
        &mut self,
        incoming: Section,
        outgoing: Section,
        distance: f64,
        trim_at_intersection: bool,
    ) -> Result<(), StrokeError> {
        self.charge(1)?;
        let p = incoming.b;
        let turn = orient2d_sign(
            [incoming.a.x, incoming.a.y],
            [p.x, p.y],
            [outgoing.b.x, outgoing.b.y],
        )
        .map_err(|_| StrokeError::NumericResolution)?
        .sign;
        let dot = incoming.direction.dot(outgoing.direction).clamp(-1., 1.);
        let (a, b) = if distance > 0. {
            (incoming.right_b, outgoing.right_a)
        } else {
            (incoming.left_b, outgoing.left_a)
        };
        let edge = StrokePieceSource::Edge(incoming.index);
        let join = StrokePieceSource::Join(outgoing.start_vertex);
        if turn == PredicateSign::Zero && dot >= 0. {
            return self.append(b, edge);
        }
        let concave =
            turn != PredicateSign::Zero && (turn == PredicateSign::Negative) == (distance > 0.);
        let denominator = 1. + dot;
        if concave {
            // 内角的交点若在两邻段各自前1/4范围内，则两端合计仍留下半条边，
            // 可直接连接同一等距边；避免为长/密集曲线生成可消去的负绕数小环。
            // 短段和过度内缩仍走Clipper的负绕数补片，不能以反向边制造假材料。
            let trim =
                self.radius * rcmg_traits::DifferentiableScalar::sqrt((1. - dot) / denominator);
            if denominator > 0.
                && trim.is_finite()
                && (trim_at_intersection || trim <= incoming.length.min(outgoing.length) * 0.25)
            {
                return self.append(p + ((a - p) + (b - p)) / denominator, edge);
            }
            self.append(a, edge)?;
            self.append(p, join)?;
            return self.append(b, join);
        }
        // 笔划允许原地回头，沿用原来的方切处理。扫掠调用方提前拒绝折返。
        if denominator > 0. && matches!(self.options.join.effective(dot)?, OffsetJoin::Miter { .. })
        {
            return self.append(p + ((a - p) + (b - p)) / denominator, edge);
        }
        let cross = (incoming.direction.x * outgoing.direction.y
            - incoming.direction.y * outgoing.direction.x)
            .abs();
        let angle = cross.atan2(dot);
        match self.options.join {
            OffsetJoin::Round => self.arc(p, a, b, angle * distance.signum(), edge, join),
            OffsetJoin::Bevel => {
                self.append(a, edge)?;
                self.append(b, join)
            }
            _ => {
                let extension = self.radius * (angle * 0.25).tan();
                self.append(a + incoming.direction * extension, edge)?;
                self.append(b - outgoing.direction * extension, join)
            }
        }
    }
    pub fn cap(
        &mut self,
        p: XY<f64>,
        direction: XY<f64>,
        a: XY<f64>,
        b: XY<f64>,
        index: usize,
    ) -> Result<(), StrokeError> {
        self.charge(1)?;
        let source = StrokePieceSource::Cap(index);
        match self.options.cap {
            OffsetCap::Butt => self.append(b, source),
            OffsetCap::Square => {
                self.append(a + direction * self.radius, source)?;
                self.append(b + direction * self.radius, source)?;
                self.append(b, source)
            }
            OffsetCap::Round => self.arc(p, a, b, core::f64::consts::PI, source, source),
        }
    }
    fn arc(
        &mut self,
        p: XY<f64>,
        a: XY<f64>,
        b: XY<f64>,
        sweep: f64,
        first: StrokePieceSource,
        source: StrokePieceSource,
    ) -> Result<(), StrokeError> {
        let ratio = (self.options.arc_tolerance_m / self.radius * 0.5).min(0.5);
        let step = (4. * ratio.sqrt().asin()).min(core::f64::consts::FRAC_PI_2);
        if step <= 0. {
            return Err(StrokeError::NumericResolution);
        }
        let steps = (sweep.abs() / step).ceil().max(1.);
        if steps + 1. > self.remaining() as f64 {
            return Err(StrokeError::BudgetExceeded);
        }
        let start = (a.y - p.y).atan2(a.x - p.x);
        self.append(a, first)?;
        for i in 1..steps as usize {
            let angle = start + sweep * (i as f64 / steps);
            self.append(p + XY::new(angle.cos(), angle.sin()) * self.radius, source)?;
        }
        self.append(b, source)
    }
}

/// 单个连续转角的偏移向量（m），相对中点，按入段到出段排列。正距取右侧。
/// 凸侧与笔划完全共用连接核。凹侧只返回两偏移直线的交点，供需要保持截面
/// 对应关系的调用方逐段检查剩余长度。拒绝零段及折返，不执行材料并集。
pub fn offset_join_points(
    [a, p, b]: [XY<f64>; 3],
    distance_m: f64,
    options: StrokeOptions,
) -> Result<alloc::vec::Vec<XY<f64>>, StrokeError> {
    if !distance_m.is_finite()
        || distance_m == 0.
        || a == p
        || b == p
        || ![a, p, b].into_iter().all(super::build::finite)
    {
        return Err(StrokeError::InvalidInput);
    }
    if options.max_input_vertices < 3 {
        return Err(StrokeError::BudgetExceeded);
    }
    let zero = XY::new(0., 0.);
    let radius = distance_m.abs();
    let mut out = Builder::new(zero, radius, options, |_| true)?;
    let incoming = Section::new(0, 1, a - p, zero, radius)?;
    let outgoing = Section::new(1, 2, zero, b - p, radius)?;
    if incoming.direction.dot(outgoing.direction) <= -1. {
        return Err(StrokeError::NumericResolution);
    }
    out.emit_join(incoming, outgoing, distance_m, true)?;
    Ok(out.vertices)
}
