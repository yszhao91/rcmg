//! Clipper2的连续偏移轮廓构造：外角连接、内角负绕数补片和最终Positive裁剪。
use super::{build::Section, outline::Builder, types::*};
use rcmg_core::XY;
use rcmg_geometry::{PredicateSign, orient2d_sign};
impl<F: FnMut(usize) -> bool> Builder<F> {
    pub fn corner(
        &mut self,
        incoming: Section,
        outgoing: Section,
        distance: f64,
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
                && trim <= incoming.length.min(outgoing.length) * 0.25
            {
                return self.append(p + ((a - p) + (b - p)) / denominator, edge);
            }
            self.append(a, edge)?;
            self.append(p, join)?;
            return self.append(b, join);
        }
        if let OffsetJoin::Miter { limit } = self.options.join
            && denominator > 0.
            && rcmg_traits::DifferentiableScalar::sqrt(2. / denominator) <= limit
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
