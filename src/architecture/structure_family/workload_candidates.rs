//! 专业 CAD 工作负载使用的结构后端候选。
//!
//! 候选只保存稳定后端 ID 和真实根结构族，不保存 Rust 类型。实现事实由各 owner
//! crate 的叶目录和运行时 `StructureBackendState` 提供。

use super::workload_profile::StructureBackendCandidate as Backend;

const fn candidate(
    backend_id: &'static str,
    family_id: &'static str,
    strength: &'static str,
    limitation: &'static str,
) -> Backend {
    Backend {
        backend_id,
        family_id,
        strength,
        limitation,
    }
}

pub(super) const DYNAMIC_AABB: Backend = candidate(
    "broad_phase.dynamic_aabb_tree",
    "spatial.bounds_hierarchy",
    "动态对象增删、包围盒更新和宽相位查询成本稳定",
    "最近邻和高维参数空间不是优势场景",
);
pub(super) const SAH_BVH: Backend = candidate(
    "bounds.bvh",
    "spatial.bounds_hierarchy",
    "静态或低频更新几何的射线和求交遍历效率高",
    "频繁拓扑更新可能需要重建或旋转优化",
);
pub(super) const RTREE: Backend = candidate(
    "range.rstar_tree",
    "spatial.region_tree",
    "动态范围查询和非均匀包围盒数据适应性好",
    "重叠节点会增加最坏情况访问量",
);
pub(super) const QUADTREE: Backend = candidate(
    "range.loose_quadtree",
    "spatial.region_tree",
    "二维窗口查询和跨单元图元更新简单",
    "非均匀密集区域需要分裂与合并迟滞",
);
pub(super) const KD_TREE: Backend = candidate(
    "metric.kd_tree",
    "spatial.nearest_metric",
    "低维静态点集的精确最近邻性能成熟",
    "动态更新和退化分布会削弱性能",
);
pub(super) const COVER_TREE: Backend = candidate(
    "metric.cover_tree",
    "spatial.nearest_metric",
    "仅依赖度量距离，适合非欧空间",
    "常数开销和实现复杂度较高",
);
pub(super) const HNSW: Backend = candidate(
    "approx.hnsw",
    "spatial.approximate_nearest",
    "高召回图导航适合大规模高维描述子和交互式检索",
    "必须以 recall@k、距离比、构建内存和 ef 参数报告质量，不能用于精确 CAD 判定",
);
pub(super) const IVF_PQ: Backend = candidate(
    "approx.ivf_pq",
    "spatial.approximate_nearest",
    "倒排分区与乘积量化适合超大规模、受内存预算约束的数据",
    "量化误差和训练分布漂移必须可观测，结果只能进入精确复核阶段",
);
pub(super) const RANDOMIZED_KD_FOREST: Backend = candidate(
    "approx.randomized_kd_forest",
    "spatial.approximate_nearest",
    "多棵随机分割树便于按搜索检查数调节延迟与召回",
    "高维退化仍存在且需要固定随机种子保证可复现诊断",
);
pub(super) const POINT_LOCATION: Backend = candidate(
    "location.trapezoidal_map",
    "spatial.point_location",
    "二维 subdivision 点定位与增量构建语义明确",
    "退化交点需要认证谓词",
);
pub(super) const INTERVAL_TREE: Backend = candidate(
    "location.interval_tree",
    "spatial.interval_scan",
    "参数区间、扫线活动集和重叠查询稳定",
    "多维范围必须组合其他结构",
);
pub(super) const CURVE_INTERVAL: Backend = candidate(
    "parameter.curve_interval",
    "parameter.curve",
    "曲线参数区间裁剪和局部候选生成直接",
    "最终交点仍需认证复核",
);
pub(super) const SURFACE_PATCH: Backend = candidate(
    "parameter.surface_patch",
    "parameter.surface",
    "UV patch 包围和裁剪定位可分层缩小范围",
    "周期缝和极点需要领域适配",
);
pub(super) const SPARSE_VOXEL: Backend = candidate(
    "voxel.sparse_octree",
    "spatial.voxel_field",
    "三维稀疏占据和局部细化表达直接",
    "规划后端，深度与窄带预算尚未交付",
);
pub(super) const MORTON_ORDER: Backend = candidate(
    "ordering.morton",
    "spatial.ordering",
    "空间局部性可映射为确定性顺序分块",
    "曲线邻近必须保守复核",
);
pub(super) const PAGED_SPATIAL: Backend = candidate(
    "out_of_core.paged_btree",
    "spatial.out_of_core",
    "分页范围扫描与按需装载边界清晰",
    "规划后端，尚无生产外存实现",
);
pub(super) const CERTIFIED_NUMERIC: Backend = candidate(
    "numeric.interval64",
    "numeric.certified_representation",
    "区间、展开式和精确回退统一承载认证结果",
    "规划叶目录尚未接入",
);
pub(super) const IMPLICIT_VOLUME: Backend = candidate(
    "geometry.sparse_implicit_volume",
    "geometry.implicit_volume",
    "SDF、材料场和混合建模共享体场语义",
    "规划叶目录尚未接入",
);
pub(super) const PLANAR_ARRANGEMENT: Backend = candidate(
    "topology.planar_arrangement",
    "topology.planar_subdivision",
    "二维排列、环和面域具有明确拓扑语义",
    "稳健谓词和完整点定位仍需加强",
);
pub(super) const BREP_ADJACENCY: Backend = candidate(
    "topology.exact_brep_adjacency",
    "topology.brep_adjacency",
    "顶点、边、环、面和壳关联由单一权威结构维护",
    "持久命名仍需 provenance 层",
);
pub(super) const RADIAL_CELL: Backend = candidate(
    "topology.radial_cell_complex",
    "topology.nonmanifold_cell",
    "表达非流形边和混合维胞腔",
    "规划后端，事务不变量尚未交付",
);
pub(super) const BOOLEAN_SET: Backend = candidate(
    "topology.regularized_boolean_set",
    "topology.boolean_set",
    "正则集合、胞腔分类和精确布尔语义统一",
    "规划后端，不能由三角网格布尔冒充",
);
pub(super) const MESH_HALFEDGE: Backend = candidate(
    "mesh.halfedge_connectivity",
    "mesh.connectivity",
    "局部网格编辑与邻域遍历直接",
    "非流形径向关联尚未交付",
);
pub(super) const MESH_MULTIRES: Backend = candidate(
    "mesh.progressive_multiresolution",
    "mesh.multiresolution",
    "LOD、误差树和流式层次共享结构",
    "规划后端，当前 QEM 简化不等于渐进网格",
);
pub(super) const INCIDENCE_GRAPH: Backend = candidate(
    "constraint.incidence_graph",
    "constraint.bipartite_graph",
    "变量约束关系和局部影响域统一",
    "数值秩仍需结合 Jacobian",
);
pub(super) const DM: Backend = candidate(
    "constraint.dm_decomposition",
    "constraint.decomposition",
    "结构性欠约束、良定和过约束区域可分解",
    "不能替代数值秩和尺度诊断",
);
pub(super) const SPARSE_JACOBIAN: Backend = candidate(
    "constraint.sparse_jacobian_pattern",
    "constraint.jacobian_pattern",
    "复用块稀疏模式并驱动增量求解",
    "自由度变化后必须按 revision 失效",
);
pub(super) const KINEMATIC_GRAPH: Backend = candidate(
    "constraint.kinematic_graph",
    "constraint.kinematic_graph",
    "运动副、闭环和传动关系使用独立机构图",
    "规划后端，不能混入几何配合枚举",
);
pub(super) const SPARSE_MATRIX: Backend = candidate(
    "numeric.csr",
    "numeric.sparse_matrix",
    "CSR/CSC/BSR 为求解器提供统一稀疏存储",
    "叶级数值目录尚未接入",
);
pub(super) const BLOCK_SYSTEM: Backend = candidate(
    "numeric.variable_block_csr",
    "numeric.block_system",
    "Schur/KKT 块布局表达装配与约束耦合",
    "叶级数值目录尚未接入",
);
pub(super) const FEATURE_DAG: Backend = candidate(
    "graph.feature_dag",
    "graph.dependency",
    "特征拓扑排序、循环检测和脏传播语义明确",
    "通用图叶目录尚未接入",
);
pub(super) const REVISION_DAG: Backend = candidate(
    "graph.revision_dag",
    "graph.revision_cache",
    "派生缓存按依赖和修订精确失效",
    "预算缓存和并发快照尚未统一",
);
pub(super) const STABLE_HANDLE: Backend = candidate(
    "identity.generational_arena",
    "identity.stable_handle",
    "代际句柄检测悬空引用并保持紧凑存储",
    "不能单独解决拓扑跨重建映射",
);
pub(super) const VERSIONED_SNAPSHOT: Backend = candidate(
    "identity.versioned_snapshot",
    "identity.versioned_snapshot",
    "不可变快照支持撤销重做和并行读",
    "大值更新需要结构共享预算",
);
pub(super) const OCCURRENCE_GRAPH: Backend = candidate(
    "assembly.tree_occurrence",
    "assembly.occurrence_graph",
    "定义实例分离并支持子装配层级",
    "装配叶目录尚未接入",
);
pub(super) const STORAGE_PAGES: Backend = candidate(
    "storage.paged_spatial",
    "storage.paged_spatial",
    "事务页、范围扫描和缓存淘汰统一",
    "存储端口叶目录尚未接入",
);
