use super::{PolylinePath, PolylinePathError as Error, PolylineSample, PolylineVertexSide};
use crate::scalar::is_finite;
use alloc::vec::Vec;
use rcmg_core::{FloatScalar, reduction::norm};

impl<T: FloatScalar> PolylinePath<'_, T> {
    /// 按闭区间内的累计米距离取点，拐角选择出段；不进行空间最近点投影。
    pub fn sample(&self, distance_m: T) -> Result<PolylineSample<T>, Error> {
        self.sample_with_side(distance_m, PolylineVertexSide::Outgoing)
    }

    /// 显式选择内部顶点的入段/出段切向；起点和终点只选择实际存在的段。
    pub fn sample_with_side(
        &self,
        distance_m: T,
        side: PolylineVertexSide,
    ) -> Result<PolylineSample<T>, Error> {
        self.check_distance(distance_m)?;
        let index = self
            .stations_m
            .partition_point(|value| match side {
                PolylineVertexSide::Incoming => *value < distance_m,
                PolylineVertexSide::Outgoing => *value <= distance_m,
            })
            .saturating_sub(1)
            .min(self.points_m.len() - 2);
        Ok(self.sample_segment(distance_m, index))
    }

    /// 裁剪闭区间，保留所有内部源顶点及样本来源；零长区间只返回一个点。
    ///
    /// 返回的距离仍相对于原路径起点，不重新归零；不自动反转倒置区间。
    pub fn slice(&self, start_m: T, end_m: T) -> Result<Vec<PolylineSample<T>>, Error> {
        let start = self.sample(start_m)?;
        let end = self.sample(end_m)?;
        if start_m > end_m {
            return Err(Error::InvalidSamplingRange);
        }
        let first = self.stations_m.partition_point(|value| *value <= start_m);
        let last = self.stations_m.partition_point(|value| *value < end_m);
        let count = if start_m == end_m {
            1
        } else {
            last - first + 2
        };
        let mut output = self.output(count)?;
        output.push(start);
        if start_m != end_m {
            for index in first..last {
                output.push(self.sample_segment(self.stations_m[index], index));
            }
            output.push(end);
        }
        Ok(output)
    }

    /// 将全路径按累计长度均分为指定段数，包含原起终点，共segments+1个样本。
    ///
    /// 等分的是路径弧长；跨拐角的相邻样本欧氏距离不保证等长。
    pub fn resample(&self, segments: usize) -> Result<Vec<PolylineSample<T>>, Error> {
        if segments == 0 {
            return Err(Error::InvalidSamplingRange);
        }
        let count = segments.checked_add(1).ok_or(Error::OutputLimitExceeded {
            requested: usize::MAX,
            maximum: self.limits.max_output_samples,
        })?;
        let mut output = self.output(count)?;
        let mut segment = 0;
        for index in 0..=segments {
            // 先取[0,1]比值再乘，避免total*index的中间溢出。
            let distance_m =
                self.total_length_m() * (count_scalar::<T>(index) / count_scalar::<T>(segments));
            if output
                .last()
                .is_some_and(|sample: &PolylineSample<T>| sample.distance_m >= distance_m)
            {
                return Err(Error::UnrepresentableSampling {
                    sample_index: index,
                });
            }
            // 有序批量采样只前进遍历段，避免每个样本重复二分查找。
            while segment + 2 < self.stations_m.len() && self.stations_m[segment + 1] <= distance_m
            {
                segment += 1;
            }
            output.push(self.sample_segment(distance_m, segment));
        }
        Ok(output)
    }

    /// 用不大于指定值的弧长步距均匀采样，保留终点；不把间距解释成样本数。
    /// 会核对实际浮点距离差；舍入超过上限时在预算内继续细分，不承诺最少样本数。
    pub fn resample_by_max_spacing(
        &self,
        maximum_spacing_m: T,
    ) -> Result<Vec<PolylineSample<T>>, Error> {
        if !is_finite(maximum_spacing_m) || maximum_spacing_m <= T::ZERO {
            return Err(Error::InvalidSamplingRange);
        }
        let mut low = 1_usize;
        let maximum_segments = self.limits.max_output_samples.saturating_sub(1);
        let mut high = maximum_segments;
        if high == 0 || self.total_length_m() / count_scalar::<T>(high) > maximum_spacing_m {
            return Err(Error::OutputLimitExceeded {
                requested: usize::MAX,
                maximum: self.limits.max_output_samples,
            });
        }
        // 最多usize::BITS步整数二分，不窄化T，也不增加第二套数值trait。
        while low < high {
            let middle = low + (high - low) / 2;
            if self.total_length_m() / count_scalar::<T>(middle) > maximum_spacing_m {
                low = middle + 1;
            } else {
                high = middle;
            }
        }
        loop {
            let samples = self.resample(low)?;
            if samples
                .windows(2)
                .all(|pair| pair[1].distance_m - pair[0].distance_m <= maximum_spacing_m)
            {
                return Ok(samples);
            }
            // 先释放本批内存再细分；倍增限制重复计算次数，最后仍尝试完整预算。
            drop(samples);
            if low == maximum_segments {
                return Err(Error::OutputLimitExceeded {
                    requested: self.limits.max_output_samples.saturating_add(1),
                    maximum: self.limits.max_output_samples,
                });
            }
            low = low.saturating_mul(2).min(maximum_segments);
        }
    }

    fn check_distance(&self, value: T) -> Result<(), Error> {
        if !is_finite(value) || value < T::ZERO || value > self.total_length_m() {
            Err(Error::InvalidDistance)
        } else {
            Ok(())
        }
    }

    fn output(&self, count: usize) -> Result<Vec<PolylineSample<T>>, Error> {
        if count > self.limits.max_output_samples {
            return Err(Error::OutputLimitExceeded {
                requested: count,
                maximum: self.limits.max_output_samples,
            });
        }
        let mut output = Vec::new();
        output
            .try_reserve_exact(count)
            .map_err(|_| Error::AllocationFailed)?;
        Ok(output)
    }

    fn sample_segment(&self, distance_m: T, index: usize) -> PolylineSample<T> {
        let a = self.points_m[index];
        let b = self.points_m[index + 1];
        let start = self.stations_m[index];
        let end = self.stations_m[index + 1];
        let t = (distance_m - start) / (end - start);
        let delta = b - a;
        let length = norm([delta.x, delta.y, delta.z].into_iter());
        let position_m = if t == T::ZERO {
            a
        } else if t == T::ONE {
            b
        } else {
            a * (T::ONE - t) + b * t
        };
        PolylineSample {
            position_m,
            tangent: delta / length,
            distance_m,
            segment_index: index,
            segment_parameter: t,
        }
    }
}

/// 复用原Scalar常量转换；拆为精确f32小整数，避免f64路径的计数先丢低位。
fn count_scalar<T: FloatScalar>(mut value: usize) -> T {
    let mut result = T::ZERO;
    let mut place = T::ONE;
    while value != 0 {
        result = result + T::from_f32((value & 65535) as f32) * place;
        value >>= 16;
        if value != 0 {
            place = place * T::from_f32(65536.0);
        }
    }
    result
}
