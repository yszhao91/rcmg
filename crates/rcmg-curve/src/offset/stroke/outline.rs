//! 连续有向轮廓存储；不制造逐边矩形带及大量内部径向边。
use super::{build::finite, types::*};
use alloc::vec::Vec;
use rcmg_core::XY;
use rcmg_geometry::Polygon2;
pub(super) struct Builder<F> {
    pub pieces: Vec<StrokePiece>,
    pub work: usize,
    pub radius: f64,
    pub options: StrokeOptions,
    control: F,
    origin: XY<f64>,
    pub(super) vertices: Vec<XY<f64>>,
    incoming: Vec<StrokePieceSource>,
    generated: usize,
}
impl<F: FnMut(usize) -> bool> Builder<F> {
    pub fn new(
        origin: XY<f64>,
        radius: f64,
        options: StrokeOptions,
        control: F,
    ) -> Result<Self, StrokeError> {
        if !options.arc_tolerance_m.is_finite()
            || options.arc_tolerance_m <= 0.
            || matches!(options.join, OffsetJoin::Miter { limit } if !limit.is_finite() || limit < 1.)
        {
            return Err(StrokeError::InvalidInput);
        }
        let mut b = Self {
            pieces: Vec::new(),
            work: 0,
            radius,
            options,
            control,
            origin,
            vertices: Vec::new(),
            incoming: Vec::new(),
            generated: 0,
        };
        b.charge(0)?;
        Ok(b)
    }
    pub fn charge(&mut self, count: usize) -> Result<(), StrokeError> {
        self.work = self
            .work
            .checked_add(count)
            .ok_or(StrokeError::BudgetExceeded)?;
        if self.work > self.options.max_work {
            return Err(StrokeError::BudgetExceeded);
        }
        if !(self.control)(self.work) {
            return Err(StrokeError::Cancelled);
        }
        Ok(())
    }
    pub fn append(&mut self, point: XY<f64>, source: StrokePieceSource) -> Result<(), StrokeError> {
        self.charge(1)?;
        if !finite(point) {
            return Err(StrokeError::NumericResolution);
        }
        if self.vertices.last() == Some(&point) {
            return Ok(());
        }
        self.generated = self
            .generated
            .checked_add(1)
            .ok_or(StrokeError::BudgetExceeded)?;
        if self.generated > self.options.max_generated_vertices {
            return Err(StrokeError::BudgetExceeded);
        }
        self.vertices
            .try_reserve(1)
            .map_err(|_| StrokeError::BudgetExceeded)?;
        self.incoming
            .try_reserve(1)
            .map_err(|_| StrokeError::BudgetExceeded)?;
        self.vertices.push(point);
        self.incoming.push(source);
        Ok(())
    }
    pub fn remaining(&self) -> usize {
        self.options
            .max_generated_vertices
            .saturating_sub(self.generated)
    }
    pub fn finish(&mut self) -> Result<(), StrokeError> {
        if self.vertices.len() > 1 && self.vertices.first() == self.vertices.last() {
            self.vertices.pop();
            let source = self.incoming.pop().expect("来源与顶点等长");
            self.incoming[0] = source;
        }
        let mut points = core::mem::take(&mut self.vertices);
        let mut sources = core::mem::take(&mut self.incoming);
        if points.len() < 3 {
            return Ok(());
        }
        for p in &mut points {
            *p += self.origin;
            if !finite(*p) {
                return Err(StrokeError::NumericResolution);
            }
        }
        if points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .any(|(a, b)| a == b)
        {
            return Err(StrokeError::NumericResolution);
        }
        sources.rotate_left(1);
        self.pieces.push(StrokePiece {
            polygon: Polygon2::new(points),
            sources,
        });
        Ok(())
    }
}
