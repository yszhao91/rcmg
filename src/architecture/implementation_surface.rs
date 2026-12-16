//! 基础类型、公共数值合同的源码与公共 API 所有权。
//!
//! 能力目录回答“谁负责哪类能力”，本表进一步保护容易被复制或经兼容门面泄漏的
//! 具体实现类型。领域 crate 应公开场景语义和能力接口，不应重新声明或重导出这些类型。

use super::crate_boundary;

/// 一个受保护基础类型或公共合同的唯一 owner。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImplementationSurfaceBoundary {
    /// Rust 类型或trait标识符。
    pub symbol: &'static str,
    /// 唯一允许声明和公开导出该类型的 crate。
    pub owner: &'static str,
}

/// 具体实现表面登记错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImplementationSurfaceRegistryError {
    /// 同一类型登记了多个 owner。
    DuplicateSymbol(&'static str),
    /// owner 没有进入 RCMG crate 边界登记。
    UnknownOwner(&'static str, &'static str),
}

/// 容易被领域层复制或泄漏的基础类型与公共合同。
///
/// 新增通用结构时，应与能力 owner 和叶级结构目录在同一变更中登记。
pub const IMPLEMENTATION_SURFACE_BOUNDARIES: &[ImplementationSurfaceBoundary] = &[
    owned("FloatConstants", "rcmg-traits"),
    owned("DifferentiableScalar", "rcmg-traits"),
    owned("FrozenNurbsView", "rcmg-curve"),
    owned("NurbsLayoutError", "rcmg-curve"),
    owned("NurbsProjectionError", "rcmg-curve"),
    owned("CurveControl", "rcmg-curve"),
    owned("CurveJet", "rcmg-curve"),
    owned("ParametricCurve", "rcmg-curve"),
    owned("ClosedCurveSegment", "rcmg-curve"),
    owned("CurveEditError", "rcmg-curve"),
    owned("CurveOffsetApproximation", "rcmg-curve"),
    owned("CubicOffsetOptions", "rcmg-curve"),
    owned("LineParameterDomain", "rcmg-geometry"),
    owned("RoundedLineIntersection", "rcmg-geometry"),
    owned("DisjointSet", "rcmg-core"),
    owned("RollbackDisjointSet", "rcmg-core"),
    owned("GenerationalArena", "rcmg-core"),
    owned("RevisionDag", "rcmg-core"),
    owned("CsrMatrix", "rcmg-linalg"),
    owned("CscMatrix", "rcmg-linalg"),
    owned("BVH", "rcmg-spatial"),
    owned("BvhIndex", "rcmg-spatial"),
    owned("DynamicAabbTree", "rcmg-spatial"),
    owned("KDTree", "rcmg-spatial"),
    owned("KdTree", "rcmg-spatial"),
    owned("OctreeIndex", "rcmg-spatial"),
    owned("QuadtreeIndex", "rcmg-spatial"),
    owned("PackedRTree", "rcmg-spatial"),
    owned("RStarTree", "rcmg-spatial"),
    owned("UniformGridIndex", "rcmg-spatial"),
    owned("ReferenceEllipsoid", "rcmg-geometry"),
    owned("GeodeticPosition", "rcmg-geometry"),
    owned("GeodesyError", "rcmg-geometry"),
    owned("GeographicTile", "rcmg-spatial"),
    owned("TileHierarchy", "rcmg-spatial"),
    owned("TileNode", "rcmg-spatial"),
    owned("TileProjection", "rcmg-spatial"),
    owned("TileView", "rcmg-spatial"),
    owned("TileSelection", "rcmg-spatial"),
    owned("TileSelectionBudget", "rcmg-spatial"),
    owned("VectorClipTile", "rcmg-algo"),
    owned("EarthworkGrid", "rcmg-mesh"),
    owned("HeightfieldEarthwork", "rcmg-mesh"),
    owned("SweepAndPruneIndex", "rcmg-spatial"),
    owned("SweptBvhIndex", "rcmg-spatial"),
    owned("TemporalIntervalIndex", "rcmg-spatial"),
    owned("SparseVoxelOctree", "rcmg-spatial"),
    owned("AdaptiveBoundsIndex", "rcmg-spatial"),
    owned("AdaptivePointIndex", "rcmg-spatial"),
    owned("DulmageMendelsohnDecomposition", "rcmg-constraints"),
];

const fn owned(symbol: &'static str, owner: &'static str) -> ImplementationSurfaceBoundary {
    ImplementationSurfaceBoundary { symbol, owner }
}

/// 查询具体实现类型的唯一 owner。
pub fn implementation_surface_owner(symbol: &str) -> Option<&'static str> {
    IMPLEMENTATION_SURFACE_BOUNDARIES
        .iter()
        .find(|entry| entry.symbol == symbol)
        .map(|entry| entry.owner)
}

/// 校验具体实现类型登记无重复且 owner 有效。
pub fn validate_implementation_surface_registry() -> Result<(), ImplementationSurfaceRegistryError>
{
    for (index, entry) in IMPLEMENTATION_SURFACE_BOUNDARIES.iter().enumerate() {
        if crate_boundary(entry.owner).is_none() {
            return Err(ImplementationSurfaceRegistryError::UnknownOwner(
                entry.symbol,
                entry.owner,
            ));
        }
        if IMPLEMENTATION_SURFACE_BOUNDARIES[index + 1..]
            .iter()
            .any(|other| other.symbol == entry.symbol)
        {
            return Err(ImplementationSurfaceRegistryError::DuplicateSymbol(
                entry.symbol,
            ));
        }
    }
    Ok(())
}
