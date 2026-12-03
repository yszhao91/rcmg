use super::{ConstantFillet, FilletError, construction::finite_point};
use crate::scalar::is_finite;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

/// 公共采样的硬上限；索引在 f32 内仍可精确表达，避免无界内存分配。
const MAX_SEGMENTS: usize = 1 << 20;

impl<T: FloatScalar> ConstantFillet<T> {
    /// 按等角分段采样，包含两个切点。最多允许 1,048,576 段。
    pub fn sample(&self, segments: usize) -> Result<Vec<XYZ<T>>, FilletError> {
        if segments == 0 {
            return Err(FilletError::InvalidSampling);
        }
        if segments > MAX_SEGMENTS {
            return Err(FilletError::SampleBudget);
        }
        let mut points = Vec::new();
        points
            .try_reserve_exact(segments + 1)
            .map_err(|_| FilletError::Allocation)?;
        for index in 0..=segments {
            let point = if index == 0 {
                self.start
            } else if index == segments {
                self.end
            } else {
                self.arc
                    .evaluate(T::from_f32(index as f32) / T::from_f32(segments as f32))
            };
            if !finite_point(point) {
                return Err(FilletError::InvalidGeometry);
            }
            points.push(point);
        }
        Ok(points)
    }

    /// 以弦中点到解析圆弧的最大偏差控制采样；不足预算明确返回错误。
    /// `tolerance` 与半径同单位，`max_segments` 为调用者的工作量预算。
    pub fn sample_with_tolerance(
        &self,
        tolerance: T,
        max_segments: usize,
    ) -> Result<Vec<XYZ<T>>, FilletError> {
        if !is_finite(tolerance) || tolerance <= T::zero() || max_segments == 0 {
            return Err(FilletError::InvalidSampling);
        }
        let limit = max_segments.min(MAX_SEGMENTS);
        let mut segments = 1usize;
        loop {
            // 2*r*sin²(角步长/4) 与 r*(1-cos(角步长/2)) 等价但不相消。
            let quarter = (self.arc.end_angle - self.arc.start_angle).abs()
                / T::from_f32((4 * segments) as f32);
            let sine = quarter.sin();
            let sagitta = self.arc.radius * (T::from_f32(2.0) * sine * sine);
            if is_finite(sagitta) && sagitta <= tolerance {
                return self.sample(segments);
            }
            if segments == limit {
                return Err(FilletError::SampleBudget);
            }
            segments = (segments * 2).min(limit);
        }
    }
}
