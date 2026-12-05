//! 原空间登记的同族描述符；查询和存储实现仍在原Owner模块。
use super::*;

pub(super) const BOUNDS_BVH: SpatialStructureDescriptor = entry!(
    "bounds.bvh",
    F::BoundsHierarchy,
    M::Implemented,
    D::Three,
    U::Refit,
    &[Q::BoundsOverlap, Q::RayCast, Q::CandidatePairs],
    Some("bvh"),
    "通用、遍历稳定、可按 SAH 构建和 refit",
    "当前不是宽节点、空间分割或 GPU LBVH",
    "B-Rep/网格拾取、射线候选、距离候选",
);

pub(super) const BOUNDS_WIDE_BVH: SpatialStructureDescriptor = entry!(
    "bounds.wide_bvh",
    F::BoundsHierarchy,
    M::Planned,
    D::Three,
    U::Refit,
    &[Q::BoundsOverlap, Q::RayCast],
    None,
    "SIMD 友好的 4/8 路遍历",
    "构建和节点布局更复杂",
    "大网格显示、批量拾取",
);

pub(super) const BOUNDS_LBVH: SpatialStructureDescriptor = entry!(
    "bounds.lbvh",
    F::BoundsHierarchy,
    M::Implemented,
    D::Three,
    U::ImmutableBuild,
    &[
        Q::BoundsOverlap,
        Q::RayCast,
        Q::CandidatePairs,
        Q::SpatialOrdering,
    ],
    Some("bvh"),
    "Morton 排序和最高差异位切分，可复用完整 BVH 查询与 refit",
    "当前为确定性 CPU 构建，查询质量通常低于高质量 SAH，尚未接入并行 radix/GPU 构建",
    "CAD 显示网格、GPU 网格、导入模型和频繁全量重建",
);

pub(super) const BOUNDS_BIH: SpatialStructureDescriptor = entry!(
    "bounds.bih",
    F::BoundsHierarchy,
    M::Planned,
    D::Three,
    U::ImmutableBuild,
    &[Q::BoundsOverlap, Q::RayCast],
    None,
    "节点紧凑、适合静态射线",
    "动态维护能力弱",
    "静态三角网格、导入模型",
);

pub(super) const BOUNDS_OBB_TREE: SpatialStructureDescriptor = entry!(
    "bounds.obb_tree",
    F::BoundsHierarchy,
    M::Planned,
    D::Three,
    U::Refit,
    &[Q::BoundsOverlap, Q::RayCast, Q::Nearest],
    None,
    "细长和旋转几何包围更紧",
    "相交代价高且 refit 复杂",
    "自由曲面、细长零件、距离查询",
);

pub(super) const BOUNDS_KDOP_TREE: SpatialStructureDescriptor = entry!(
    "bounds.kdop_tree",
    F::BoundsHierarchy,
    M::Planned,
    D::Three,
    U::Refit,
    &[Q::BoundsOverlap, Q::RayCast],
    None,
    "紧致度与 SIMD 成本可调",
    "方向集和更新策略需按负载标定",
    "碰撞、复杂装配干涉",
);

pub(super) const BOUNDS_SEGMENT_BVH_2D: SpatialStructureDescriptor = entry!(
    "bounds.segment_bvh_2d",
    F::BoundsHierarchy,
    M::Implemented,
    D::Two,
    U::ImmutableBuild,
    &[Q::Nearest],
    Some("segment_index"),
    "原Segment2/Box2、f32/f64、确定性中位划分和公共点段度量",
    "只返回距离；没有命中ID、refit或认证误差区间，算术范围失败显式报错",
    "草图材料净空、工程图边界及二维测绘线距",
);
