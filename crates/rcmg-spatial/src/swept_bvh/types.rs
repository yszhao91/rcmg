use rcmg_geometry::AABB;

/// 闭时间区间；端点相接视为重叠，以保守覆盖瞬时接触。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeInterval {
    pub(crate) start: f32,
    pub(crate) end: f32,
}

impl TimeInterval {
    pub fn new(start: f32, end: f32) -> Result<Self, SweptBvhError> {
        if start.is_finite() && end.is_finite() && start <= end {
            Ok(Self { start, end })
        } else {
            Err(SweptBvhError::InvalidTimeInterval)
        }
    }

    pub fn contains(self, time: f32) -> bool {
        time.is_finite() && self.start <= time && time <= self.end
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.start <= other.end && other.start <= self.end
    }

    /// 时间窗起点。
    pub const fn start(self) -> f32 {
        self.start
    }

    /// 时间窗终点。
    pub const fn end(self) -> f32 {
        self.end
    }
}

/// 一个稳定对象在时间窗内的保守空间包络。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SweptBounds {
    pub(crate) interval: TimeInterval,
    pub(crate) start_bounds: AABB,
    pub(crate) end_bounds: AABB,
    pub(crate) envelope: AABB,
}

impl SweptBounds {
    /// 创建任意运动包络；`envelope` 必须包含两个端点包围盒。
    pub fn conservative(
        interval: TimeInterval,
        start_bounds: AABB,
        end_bounds: AABB,
        envelope: AABB,
    ) -> Result<Self, SweptBvhError> {
        validate_bounds(&start_bounds)?;
        validate_bounds(&end_bounds)?;
        validate_bounds(&envelope)?;
        if !envelope.contains_aabb(&start_bounds) || !envelope.contains_aabb(&end_bounds) {
            return Err(SweptBvhError::NonConservativeEnvelope);
        }
        Ok(Self {
            interval,
            start_bounds,
            end_bounds,
            envelope,
        })
    }

    /// 创建线性平移或已知逐轴线性包围盒变化的运动包络。
    pub fn linear(
        interval: TimeInterval,
        start_bounds: AABB,
        end_bounds: AABB,
    ) -> Result<Self, SweptBvhError> {
        let envelope = start_bounds.union(&end_bounds);
        Self::conservative(interval, start_bounds, end_bounds, envelope)
    }

    /// 运动有效时间窗。
    pub const fn interval(self) -> TimeInterval {
        self.interval
    }

    /// 时间窗起点的包围盒。
    pub const fn start_bounds(self) -> AABB {
        self.start_bounds
    }

    /// 时间窗终点的包围盒。
    pub const fn end_bounds(self) -> AABB {
        self.end_bounds
    }

    /// 完整时间窗内的保守扫掠包围盒。
    pub const fn envelope(self) -> AABB {
        self.envelope
    }
}

/// 时空索引构造、更新或查询错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SweptBvhError {
    InvalidTimeInterval,
    InvalidBounds,
    NonConservativeEnvelope,
    DuplicateId,
    MissingId,
    DuplicateUpdate,
}

pub(super) fn validate_bounds(bounds: &AABB) -> Result<(), SweptBvhError> {
    let values = [
        bounds.min.x,
        bounds.min.y,
        bounds.min.z,
        bounds.max.x,
        bounds.max.y,
        bounds.max.z,
    ];
    if values.into_iter().all(f32::is_finite)
        && bounds.min.x <= bounds.max.x
        && bounds.min.y <= bounds.max.y
        && bounds.min.z <= bounds.max.z
    {
        Ok(())
    } else {
        Err(SweptBvhError::InvalidBounds)
    }
}
