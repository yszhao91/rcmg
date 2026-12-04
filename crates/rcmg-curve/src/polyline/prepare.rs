use super::{PolylinePath, PolylinePathError as Error, PolylinePathLimits};
use crate::scalar::is_finite;
use alloc::{borrow::Cow, vec::Vec};
use rcmg_core::{FloatScalar, XYZ, reduction::norm};

impl<T: FloatScalar> PolylinePath<'static, T> {
    /// 复制并验证输入；持久路径不受原作者点列后续修改影响。
    pub fn new(
        points_m: &[XYZ<T>],
        minimum_segment_length_m: T,
        limits: PolylinePathLimits,
    ) -> Result<Self, Error> {
        let stations_m = prepare(points_m, minimum_segment_length_m, limits)?;
        let mut points = Vec::new();
        points
            .try_reserve_exact(points_m.len())
            .map_err(|_| Error::AllocationFailed)?;
        points.extend_from_slice(points_m);
        Ok(Self {
            points_m: Cow::Owned(points),
            stations_m,
            limits,
        })
    }

    /// 接管已拥有点列，不额外复制；校验失败时不会发布部分路径。
    pub fn from_owned(
        points_m: Vec<XYZ<T>>,
        minimum_segment_length_m: T,
        limits: PolylinePathLimits,
    ) -> Result<Self, Error> {
        let stations_m = prepare(&points_m, minimum_segment_length_m, limits)?;
        Ok(Self {
            points_m: Cow::Owned(points_m),
            stations_m,
            limits,
        })
    }

    /// 借用不可变点列；Rust借用期保证索引使用时源坐标不能被安全地修改。
    pub fn borrowed<'a>(
        points_m: &'a [XYZ<T>],
        minimum_segment_length_m: T,
        limits: PolylinePathLimits,
    ) -> Result<PolylinePath<'a, T>, Error> {
        let stations_m = prepare(points_m, minimum_segment_length_m, limits)?;
        Ok(PolylinePath {
            points_m: Cow::Borrowed(points_m),
            stations_m,
            limits,
        })
    }
}

impl<T: FloatScalar> PolylinePath<'_, T> {
    /// 借用已验证源点；不暴露可变坐标，避免缓存与点列失配。
    pub fn points_m(&self) -> &[XYZ<T>] {
        &self.points_m
    }
    /// 源顶点的严格递增累计米距离，首项为0。
    pub fn stations_m(&self) -> &[T] {
        &self.stations_m
    }
    /// 全长（m），不重复遍历点列。
    pub fn total_length_m(&self) -> T {
        self.stations_m[self.stations_m.len() - 1]
    }
}

fn prepare<T: FloatScalar>(
    points_m: &[XYZ<T>],
    minimum_segment_length_m: T,
    limits: PolylinePathLimits,
) -> Result<Vec<T>, Error> {
    if points_m.len() < 2 {
        return Err(Error::InsufficientPoints);
    }
    if points_m.len() > limits.max_points {
        return Err(Error::PointLimitExceeded {
            requested: points_m.len(),
            maximum: limits.max_points,
        });
    }
    if !is_finite(minimum_segment_length_m) || minimum_segment_length_m < T::ZERO {
        return Err(Error::InvalidMinimumSegmentLength);
    }
    for (index, point) in points_m.iter().enumerate() {
        if !is_finite(point.x) || !is_finite(point.y) || !is_finite(point.z) {
            return Err(Error::NonFinitePoint { index });
        }
    }
    let mut stations_m = Vec::new();
    stations_m
        .try_reserve_exact(points_m.len())
        .map_err(|_| Error::AllocationFailed)?;
    stations_m.push(T::ZERO);
    let mut total = T::ZERO;
    for (index, pair) in points_m.windows(2).enumerate() {
        let delta = pair[1] - pair[0];
        // 复用Core缩放范数，避免直接平方导致可表示长度的溢出/下溢。
        let length = norm([delta.x, delta.y, delta.z].into_iter());
        let next = total + length;
        if !is_finite(length) || !is_finite(next) || (length > T::ZERO && next <= total) {
            return Err(Error::UnrepresentableLength { index });
        }
        if length <= minimum_segment_length_m {
            return Err(Error::DegenerateSegment { index });
        }
        stations_m.push(next);
        total = next;
    }
    Ok(stations_m)
}
