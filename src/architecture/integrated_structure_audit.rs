//! 启用算法能力时的跨 crate 结构目录总审计。

use super::{
    FamilyCatalogIssue, LeafStructureCatalogIssue, LeafStructureCatalogSummary,
    StructureCatalogSummary, structure_catalog_summary, summarize_leaf_structure_catalog,
    validate_leaf_structure_catalog, validate_structure_family_catalog,
};
use rcmg_algo::{ALGORITHM_LEAF_STRUCTURE_CATALOG, ALGORITHM_STRUCTURE_CATALOG};
#[cfg(feature = "cad")]
use rcmg_cad::structure_catalog::{CAD_LEAF_STRUCTURE_CATALOG, CAD_STRUCTURE_CATALOG};
use rcmg_constraints::{CONSTRAINT_LEAF_STRUCTURE_CATALOG, CONSTRAINT_STRUCTURE_CATALOG};
use rcmg_core::structure_catalog::{CORE_LEAF_STRUCTURE_CATALOG, CORE_STRUCTURE_CATALOG};
use rcmg_geometry::structure_catalog::{
    GEOMETRY_LEAF_STRUCTURE_CATALOG, GEOMETRY_STRUCTURE_CATALOG,
};
use rcmg_linalg::{LINALG_LEAF_STRUCTURE_CATALOG, LINALG_STRUCTURE_CATALOG};
use rcmg_mesh::{MESH_LEAF_STRUCTURE_CATALOG, MESH_STRUCTURE_CATALOG};
use rcmg_scalar::structure_catalog::{SCALAR_LEAF_STRUCTURE_CATALOG, SCALAR_STRUCTURE_CATALOG};
use rcmg_spatial::{SPATIAL_LEAF_STRUCTURE_CATALOG, SPATIAL_STRUCTURE_CATALOG};
use rcmg_topo::{TOPOLOGY_LEAF_STRUCTURE_CATALOG, TOPOLOGY_STRUCTURE_CATALOG};

/// RCMG 全局结构目录中的根级或叶级问题。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RcmgStructureCatalogIssue {
    /// 根结构族目录问题。
    Root(FamilyCatalogIssue),
    /// 空间结构后端目录问题。
    Spatial(LeafStructureCatalogIssue),
    /// 约束结构后端目录问题。
    Constraint(LeafStructureCatalogIssue),
    /// 拓扑结构后端目录问题。
    Topology(LeafStructureCatalogIssue),
    /// 网格结构后端目录问题。
    Mesh(LeafStructureCatalogIssue),
    /// 核心数学结构后端目录问题。
    Core(LeafStructureCatalogIssue),
    /// 线性代数结构后端目录问题。
    LinearAlgebra(LeafStructureCatalogIssue),
    /// 通用算法结构后端目录问题。
    Algorithm(LeafStructureCatalogIssue),
    /// 标量结构后端目录问题。
    Scalar(LeafStructureCatalogIssue),
    /// 几何结构后端目录问题。
    Geometry(LeafStructureCatalogIssue),
    #[cfg(feature = "cad")]
    /// CAD 结构后端目录问题。
    Cad(LeafStructureCatalogIssue),
}

/// 全局根目录和已接入叶级目录的交付快照。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RcmgStructureDeliveryReport {
    /// 根结构族目录统计。
    pub root: StructureCatalogSummary,
    /// 空间结构后端统计。
    pub spatial: LeafStructureCatalogSummary,
    /// 约束结构后端统计。
    pub constraint: LeafStructureCatalogSummary,
    /// 拓扑结构后端统计。
    pub topology: LeafStructureCatalogSummary,
    /// 网格结构后端统计。
    pub mesh: LeafStructureCatalogSummary,
    /// 核心数学结构后端统计。
    pub core: LeafStructureCatalogSummary,
    /// 线性代数结构后端统计。
    pub linear_algebra: LeafStructureCatalogSummary,
    /// 通用算法结构后端统计。
    pub algorithm: LeafStructureCatalogSummary,
    /// 标量结构后端统计。
    pub scalar: LeafStructureCatalogSummary,
    /// 几何结构后端统计。
    pub geometry: LeafStructureCatalogSummary,
    #[cfg(feature = "cad")]
    /// CAD 结构后端统计。
    pub cad: LeafStructureCatalogSummary,
}

/// 生成可供 CLI、诊断面板和 AI 使用的确定性交付快照。
pub fn rcmg_structure_delivery_report() -> RcmgStructureDeliveryReport {
    RcmgStructureDeliveryReport {
        root: structure_catalog_summary(),
        spatial: summarize_leaf_structure_catalog(SPATIAL_STRUCTURE_CATALOG),
        constraint: summarize_leaf_structure_catalog(CONSTRAINT_STRUCTURE_CATALOG),
        topology: summarize_leaf_structure_catalog(TOPOLOGY_STRUCTURE_CATALOG),
        mesh: summarize_leaf_structure_catalog(MESH_STRUCTURE_CATALOG),
        core: summarize_leaf_structure_catalog(CORE_STRUCTURE_CATALOG),
        linear_algebra: summarize_leaf_structure_catalog(LINALG_STRUCTURE_CATALOG),
        algorithm: summarize_leaf_structure_catalog(ALGORITHM_STRUCTURE_CATALOG),
        scalar: summarize_leaf_structure_catalog(SCALAR_STRUCTURE_CATALOG),
        geometry: summarize_leaf_structure_catalog(GEOMETRY_STRUCTURE_CATALOG),
        #[cfg(feature = "cad")]
        cad: summarize_leaf_structure_catalog(CAD_STRUCTURE_CATALOG),
    }
}

/// 同时校验唯一根目录和当前已接入的 owner 叶级目录。
///
/// 新 owner crate 接入时只在这里增加一次装配，不复制其目录数据。
pub fn validate_rcmg_structure_catalogs() -> Result<(), Vec<RcmgStructureCatalogIssue>> {
    let mut issues = Vec::new();
    if let Err(root_issues) = validate_structure_family_catalog() {
        issues.extend(root_issues.into_iter().map(RcmgStructureCatalogIssue::Root));
    }
    if let Err(spatial_issues) =
        validate_leaf_structure_catalog(&SPATIAL_LEAF_STRUCTURE_CATALOG, SPATIAL_STRUCTURE_CATALOG)
    {
        issues.extend(
            spatial_issues
                .into_iter()
                .map(RcmgStructureCatalogIssue::Spatial),
        );
    }
    if let Err(constraint_issues) = validate_leaf_structure_catalog(
        &CONSTRAINT_LEAF_STRUCTURE_CATALOG,
        CONSTRAINT_STRUCTURE_CATALOG,
    ) {
        issues.extend(
            constraint_issues
                .into_iter()
                .map(RcmgStructureCatalogIssue::Constraint),
        );
    }
    if let Err(topology_issues) = validate_leaf_structure_catalog(
        &TOPOLOGY_LEAF_STRUCTURE_CATALOG,
        TOPOLOGY_STRUCTURE_CATALOG,
    ) {
        issues.extend(
            topology_issues
                .into_iter()
                .map(RcmgStructureCatalogIssue::Topology),
        );
    }
    if let Err(mesh_issues) =
        validate_leaf_structure_catalog(&MESH_LEAF_STRUCTURE_CATALOG, MESH_STRUCTURE_CATALOG)
    {
        issues.extend(mesh_issues.into_iter().map(RcmgStructureCatalogIssue::Mesh));
    }
    if let Err(core_issues) =
        validate_leaf_structure_catalog(&CORE_LEAF_STRUCTURE_CATALOG, CORE_STRUCTURE_CATALOG)
    {
        issues.extend(core_issues.into_iter().map(RcmgStructureCatalogIssue::Core));
    }
    if let Err(linalg_issues) =
        validate_leaf_structure_catalog(&LINALG_LEAF_STRUCTURE_CATALOG, LINALG_STRUCTURE_CATALOG)
    {
        issues.extend(
            linalg_issues
                .into_iter()
                .map(RcmgStructureCatalogIssue::LinearAlgebra),
        );
    }
    if let Err(algorithm_issues) = validate_leaf_structure_catalog(
        &ALGORITHM_LEAF_STRUCTURE_CATALOG,
        ALGORITHM_STRUCTURE_CATALOG,
    ) {
        issues.extend(
            algorithm_issues
                .into_iter()
                .map(RcmgStructureCatalogIssue::Algorithm),
        );
    }
    if let Err(scalar_issues) =
        validate_leaf_structure_catalog(&SCALAR_LEAF_STRUCTURE_CATALOG, SCALAR_STRUCTURE_CATALOG)
    {
        issues.extend(
            scalar_issues
                .into_iter()
                .map(RcmgStructureCatalogIssue::Scalar),
        );
    }
    if let Err(geometry_issues) = validate_leaf_structure_catalog(
        &GEOMETRY_LEAF_STRUCTURE_CATALOG,
        GEOMETRY_STRUCTURE_CATALOG,
    ) {
        issues.extend(
            geometry_issues
                .into_iter()
                .map(RcmgStructureCatalogIssue::Geometry),
        );
    }
    #[cfg(feature = "cad")]
    if let Err(cad_issues) =
        validate_leaf_structure_catalog(&CAD_LEAF_STRUCTURE_CATALOG, CAD_STRUCTURE_CATALOG)
    {
        issues.extend(cad_issues.into_iter().map(RcmgStructureCatalogIssue::Cad));
    }
    if issues.is_empty() {
        Ok(())
    } else {
        Err(issues)
    }
}
