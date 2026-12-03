use core::fmt;

/// 被索引数据的几何形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialPrimitiveKind {
    /// 无体积采样点，适合最近邻和半径查询。
    Point,
    /// 具有三维包围盒的有限对象。
    Bounds,
    /// 需要按平面分类或切分的几何 primitive。
    PlanePartition,
}

/// 索引数据随时间变化的方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialMutationPattern {
    /// 构建后不再变化。
    Static,
    /// primitive 集合不变，仅位置或包围盒变化。
    TransformOnly,
    /// 只追加新条目，已有条目保持稳定。
    AppendOnly,
    /// 少量插入、删除或移动。
    SparseDynamic,
    /// 大量条目持续变化。
    HighlyDynamic,
}

/// 空间数据的统计分布。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialDistribution {
    Unknown,
    Uniform,
    Clustered,
    Sparse,
}

/// 构建开销与查询质量之间的偏好。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialOptimizationPriority {
    BuildSpeed,
    Balanced,
    QueryQuality,
}

/// 可由空间索引加速的查询种类。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialQueryKind {
    BoundsOverlap,
    Ray,
    CandidatePairs,
    Nearest,
    Radius,
    Range,
    PlanePartition,
}

/// 归一化前的查询频率权重，不要求总和为固定值。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SpatialQueryMix {
    pub bounds_overlap: u16,
    pub ray: u16,
    pub candidate_pairs: u16,
    pub nearest: u16,
    pub radius: u16,
    pub range: u16,
    pub plane_partition: u16,
}

impl SpatialQueryMix {
    /// 返回全部查询权重。
    pub const fn total(self) -> u32 {
        self.bounds_overlap as u32
            + self.ray as u32
            + self.candidate_pairs as u32
            + self.nearest as u32
            + self.radius as u32
            + self.range as u32
            + self.plane_partition as u32
    }

    /// 返回权重最高的查询；权重相同时使用稳定的声明顺序。
    pub fn dominant(self) -> Option<SpatialQueryKind> {
        let candidates = [
            (SpatialQueryKind::BoundsOverlap, self.bounds_overlap),
            (SpatialQueryKind::Ray, self.ray),
            (SpatialQueryKind::CandidatePairs, self.candidate_pairs),
            (SpatialQueryKind::Nearest, self.nearest),
            (SpatialQueryKind::Radius, self.radius),
            (SpatialQueryKind::Range, self.range),
            (SpatialQueryKind::PlanePartition, self.plane_partition),
        ];
        candidates
            .into_iter()
            .max_by_key(|(_, weight)| *weight)
            .filter(|(_, weight)| *weight > 0)
            .map(|(kind, _)| kind)
    }

    pub const fn neighborhood_weight(self) -> u32 {
        self.bounds_overlap as u32 + self.radius as u32 + self.candidate_pairs as u32
    }
}

/// 与具体业务无关的空间索引负载画像。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpatialWorkloadProfile {
    pub dimensions: usize,
    pub primitive_count: usize,
    pub primitive_kind: SpatialPrimitiveKind,
    pub mutation: SpatialMutationPattern,
    pub distribution: SpatialDistribution,
    pub queries: SpatialQueryMix,
    /// 是否具有稳定且有限的世界范围。
    pub bounded_world: bool,
    pub optimization: SpatialOptimizationPriority,
}

impl SpatialWorkloadProfile {
    /// 静态包围盒集合的射线查询负载。
    pub const fn static_bounds_ray(
        primitive_count: usize,
        optimization: SpatialOptimizationPriority,
    ) -> Self {
        Self {
            dimensions: 3,
            primitive_count,
            primitive_kind: SpatialPrimitiveKind::Bounds,
            mutation: SpatialMutationPattern::Static,
            distribution: SpatialDistribution::Unknown,
            queries: SpatialQueryMix {
                bounds_overlap: 10,
                ray: 100,
                candidate_pairs: 0,
                nearest: 0,
                radius: 0,
                range: 0,
                plane_partition: 0,
            },
            bounded_world: true,
            optimization,
        }
    }

    /// 静态包围盒集合的候选对负载。
    pub const fn static_bounds_pairs(
        primitive_count: usize,
        optimization: SpatialOptimizationPriority,
    ) -> Self {
        Self {
            dimensions: 3,
            primitive_count,
            primitive_kind: SpatialPrimitiveKind::Bounds,
            mutation: SpatialMutationPattern::Static,
            distribution: SpatialDistribution::Unknown,
            queries: SpatialQueryMix {
                bounds_overlap: 25,
                ray: 0,
                candidate_pairs: 100,
                nearest: 0,
                radius: 0,
                range: 0,
                plane_partition: 0,
            },
            bounded_world: true,
            optimization,
        }
    }

    /// 静态包围盒集合的范围重叠查询负载。
    pub const fn static_bounds_overlap(
        primitive_count: usize,
        optimization: SpatialOptimizationPriority,
    ) -> Self {
        Self {
            dimensions: 3,
            primitive_count,
            primitive_kind: SpatialPrimitiveKind::Bounds,
            mutation: SpatialMutationPattern::Static,
            distribution: SpatialDistribution::Unknown,
            queries: SpatialQueryMix {
                bounds_overlap: 100,
                ray: 0,
                candidate_pairs: 0,
                nearest: 0,
                radius: 0,
                range: 0,
                plane_partition: 0,
            },
            bounded_world: true,
            optimization,
        }
    }

    /// 静态三维点集的精确最近邻查询负载。
    pub const fn static_points_nearest(
        primitive_count: usize,
        optimization: SpatialOptimizationPriority,
    ) -> Self {
        Self {
            dimensions: 3,
            primitive_count,
            primitive_kind: SpatialPrimitiveKind::Point,
            mutation: SpatialMutationPattern::Static,
            distribution: SpatialDistribution::Unknown,
            queries: SpatialQueryMix {
                bounds_overlap: 0,
                ray: 0,
                candidate_pairs: 0,
                nearest: 100,
                radius: 0,
                range: 0,
                plane_partition: 0,
            },
            bounded_world: true,
            optimization,
        }
    }

    /// 高频变化且近似均匀分布的局部邻域负载。
    pub const fn dynamic_uniform_neighborhood(primitive_count: usize) -> Self {
        Self {
            dimensions: 3,
            primitive_count,
            primitive_kind: SpatialPrimitiveKind::Point,
            mutation: SpatialMutationPattern::HighlyDynamic,
            distribution: SpatialDistribution::Uniform,
            queries: SpatialQueryMix {
                bounds_overlap: 0,
                ray: 0,
                candidate_pairs: 20,
                nearest: 0,
                radius: 100,
                range: 0,
                plane_partition: 0,
            },
            bounded_world: false,
            optimization: SpatialOptimizationPriority::BuildSpeed,
        }
    }

    /// 校验画像是否能安全进入索引选择器。
    pub fn validate(self) -> Result<Self, SpatialProfileError> {
        if self.dimensions == 0 {
            return Err(SpatialProfileError::ZeroDimensions);
        }
        if self.queries.total() == 0 {
            return Err(SpatialProfileError::EmptyQueryMix);
        }
        if self.primitive_kind != SpatialPrimitiveKind::Point && self.dimensions > 3 {
            return Err(SpatialProfileError::UnsupportedBoundsDimensions(
                self.dimensions,
            ));
        }
        Ok(self)
    }
}

/// 空间负载画像错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpatialProfileError {
    ZeroDimensions,
    EmptyQueryMix,
    UnsupportedBoundsDimensions(usize),
}

impl fmt::Display for SpatialProfileError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroDimensions => formatter.write_str("空间索引维度必须大于零"),
            Self::EmptyQueryMix => formatter.write_str("空间负载至少需要一种查询"),
            Self::UnsupportedBoundsDimensions(value) => {
                write!(formatter, "AABB 空间索引不支持 {value} 维数据")
            }
        }
    }
}
