//! 一般度量邻近索引的专用负载画像与选择策略。

/// 度量空间类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricSpaceKind {
    Euclidean {
        dimensions: u16,
    },
    GeneralMetric {
        intrinsic_dimension_hint: Option<u16>,
    },
}

/// 数据更新方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricMutationPattern {
    Immutable,
    Batched,
    Incremental,
}

/// 邻近查询权重。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MetricQueryMix {
    pub nearest: u16,
    pub k_nearest: u16,
    pub radius: u16,
}

impl MetricQueryMix {
    pub const fn total(self) -> u32 {
        self.nearest as u32 + self.k_nearest as u32 + self.radius as u32
    }
}

/// 度量索引负载画像。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricWorkloadProfile {
    pub space: MetricSpaceKind,
    pub mutation: MetricMutationPattern,
    pub queries: MetricQueryMix,
    pub item_count: usize,
}

/// 当前策略能够实际装配的度量索引。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricIndexKind {
    KdTree,
    VpTree,
}

impl MetricIndexKind {
    pub const fn backend_id(self) -> &'static str {
        match self {
            Self::KdTree => "metric.kd_tree",
            Self::VpTree => "metric.vp_tree",
        }
    }
}

/// 选择该后端的主要原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricSelectionReason {
    LowDimensionalEuclidean,
    GeneralMetricDistanceOnly,
    HighDimensionalExactFallback,
    BatchedRebuildAccepted,
}

/// 度量索引选择策略。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MetricSelectionPolicy {
    pub allow_experimental: bool,
    pub allow_full_rebuild: bool,
}

/// 可执行的度量索引计划。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetricIndexPlan {
    pub kind: MetricIndexKind,
    pub reason: MetricSelectionReason,
    pub requires_full_rebuild: bool,
    pub experimental: bool,
    /// 后端正确但预计会发生明显性能退化。
    pub expected_degradation: bool,
}

impl MetricIndexPlan {
    pub const fn backend_id(self) -> &'static str {
        self.kind.backend_id()
    }
}

/// 度量索引负载或交付错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricSelectionError {
    EmptyQueryMix,
    ZeroDimensions,
    RebuildForbidden { recommended_backend: &'static str },
    ExperimentalBackendForbidden { recommended_backend: &'static str },
}

/// 根据度量语义选择后端，而不是把所有邻近查询都固定为 KD-tree。
pub struct MetricIndexSelector;

impl MetricIndexSelector {
    pub fn select(
        profile: MetricWorkloadProfile,
        policy: MetricSelectionPolicy,
    ) -> Result<MetricIndexPlan, MetricSelectionError> {
        validate_profile(profile)?;
        let requires_full_rebuild = profile.mutation != MetricMutationPattern::Immutable;
        if profile.mutation == MetricMutationPattern::Incremental && !policy.allow_full_rebuild {
            return Err(MetricSelectionError::RebuildForbidden {
                recommended_backend: "metric.cover_tree",
            });
        }

        match profile.space {
            MetricSpaceKind::Euclidean { dimensions } if dimensions <= 12 => Ok(MetricIndexPlan {
                kind: MetricIndexKind::KdTree,
                reason: if requires_full_rebuild {
                    MetricSelectionReason::BatchedRebuildAccepted
                } else {
                    MetricSelectionReason::LowDimensionalEuclidean
                },
                requires_full_rebuild,
                experimental: false,
                expected_degradation: false,
            }),
            MetricSpaceKind::Euclidean { .. } if policy.allow_experimental => Ok(MetricIndexPlan {
                kind: MetricIndexKind::VpTree,
                reason: MetricSelectionReason::HighDimensionalExactFallback,
                requires_full_rebuild,
                experimental: true,
                expected_degradation: true,
            }),
            MetricSpaceKind::Euclidean { .. } => Ok(MetricIndexPlan {
                kind: MetricIndexKind::KdTree,
                reason: MetricSelectionReason::HighDimensionalExactFallback,
                requires_full_rebuild,
                experimental: false,
                expected_degradation: true,
            }),
            MetricSpaceKind::GeneralMetric { .. } if policy.allow_experimental => {
                Ok(MetricIndexPlan {
                    kind: MetricIndexKind::VpTree,
                    reason: MetricSelectionReason::GeneralMetricDistanceOnly,
                    requires_full_rebuild,
                    experimental: true,
                    expected_degradation: false,
                })
            }
            MetricSpaceKind::GeneralMetric { .. } => {
                Err(MetricSelectionError::ExperimentalBackendForbidden {
                    recommended_backend: "metric.vp_tree",
                })
            }
        }
    }
}

fn validate_profile(profile: MetricWorkloadProfile) -> Result<(), MetricSelectionError> {
    if profile.queries.total() == 0 {
        return Err(MetricSelectionError::EmptyQueryMix);
    }
    if matches!(profile.space, MetricSpaceKind::Euclidean { dimensions: 0 }) {
        return Err(MetricSelectionError::ZeroDimensions);
    }
    Ok(())
}
