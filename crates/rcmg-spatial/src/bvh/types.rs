use alloc::vec::Vec;
use rcmg_geometry::AABB;

/// BVH 构建策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BvhBuildStrategy {
    /// 完整表面积启发式，适合高质量静态索引。
    #[default]
    SurfaceAreaHeuristic,
    /// 沿最长轴中位数切分，适合快速构建。
    Median,
    /// Morton 排序后按最高差异位切分，适合频繁全量重建和并行化。
    LinearMorton,
}

/// BVH 构建选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BvhBuildOptions {
    /// 单个叶节点允许的最大 primitive 数量。
    pub max_leaf_size: usize,
    /// 构建策略。
    pub strategy: BvhBuildStrategy,
}

impl BvhBuildOptions {
    pub(crate) fn normalized(self) -> Self {
        Self {
            max_leaf_size: self.max_leaf_size.max(1),
            strategy: self.strategy,
        }
    }
}

impl Default for BvhBuildOptions {
    fn default() -> Self {
        Self {
            max_leaf_size: 4,
            strategy: BvhBuildStrategy::SurfaceAreaHeuristic,
        }
    }
}

/// BVH 节点。primitive 数据由调用方持有，节点只保存稳定索引。
#[derive(Debug, Clone)]
pub enum BVHNode {
    /// 叶节点。
    Leaf {
        aabb: AABB,
        primitive_indices: Vec<usize>,
    },
    /// 内部节点。
    Internal {
        aabb: AABB,
        left: usize,
        right: usize,
    },
}

impl BVHNode {
    /// 节点包围盒。
    pub fn aabb(&self) -> &AABB {
        match self {
            Self::Leaf { aabb, .. } | Self::Internal { aabb, .. } => aabb,
        }
    }

    /// 是否为叶节点。
    pub fn is_leaf(&self) -> bool {
        matches!(self, Self::Leaf { .. })
    }

    /// 叶节点 primitive 索引，内部节点返回空切片。
    pub fn primitive_indices(&self) -> &[usize] {
        match self {
            Self::Leaf {
                primitive_indices, ..
            } => primitive_indices,
            Self::Internal { .. } => &[],
        }
    }

    /// 左子节点索引。仅内部节点有效。
    pub fn left_child(&self) -> usize {
        match self {
            Self::Internal { left, .. } => *left,
            Self::Leaf { .. } => panic!("叶节点没有左子节点"),
        }
    }

    /// 右子节点索引。仅内部节点有效。
    pub fn right_child(&self) -> usize {
        match self {
            Self::Internal { right, .. } => *right,
            Self::Leaf { .. } => panic!("叶节点没有右子节点"),
        }
    }

    pub(crate) fn set_aabb(&mut self, value: AABB) {
        match self {
            Self::Leaf { aabb, .. } | Self::Internal { aabb, .. } => *aabb = value,
        }
    }
}

/// 基于 AABB 的不可变拓扑 BVH，可通过 `refit` 更新包围盒。
#[derive(Debug, Clone)]
pub struct BVH {
    pub(super) nodes: Vec<BVHNode>,
    pub(super) primitive_aabbs: Vec<AABB>,
    pub(super) options: BvhBuildOptions,
    // 全输入有限有序资格只在构建/refit检查一次；新有界查询不逐次全扫表。
    pub(super) finite_bounds: bool,
}
