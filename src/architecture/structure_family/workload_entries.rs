//! 专业 CAD 工作负载画像登记表。

/// 将工作负载目录 DSL 展开为具名画像，目录声明不暴露高参数函数接口。
macro_rules! profile {
    (
        $id:expr,
        $domain:expr,
        $problem:expr,
        $query_shapes:expr,
        $mutation:expr,
        $correctness:expr,
        $required_family_ids:expr,
        $preferred_backends:expr,
        $fallback_backends:expr,
        $selection_factors:expr $(,)?
    ) => {
        StructureWorkloadProfile {
            id: $id,
            domain: $domain,
            problem: $problem,
            query_shapes: $query_shapes,
            mutation: $mutation,
            correctness: $correctness,
            required_family_ids: $required_family_ids,
            preferred_backends: $preferred_backends,
            fallback_backends: $fallback_backends,
            selection_factors: $selection_factors,
        }
    };
}

use super::workload_candidates::*;
use super::workload_profile::{
    StructureCorrectnessClass as Correctness, StructureMutationPattern as Mutation,
    StructureQueryShape as Query, StructureWorkloadProfile,
};

/// RCMG 的专业结构工作负载目录。
pub static RCMG_STRUCTURE_WORKLOAD_PROFILES: &[StructureWorkloadProfile] = &[
    profile!(
        "cad.viewport.selection",
        "视口选择",
        "动态场景的点选、框选、套索和视锥筛选",
        &[Query::Range, Query::Intersection],
        Mutation::FullyDynamic,
        Correctness::ConservativeBroadPhase,
        &["spatial.bounds_hierarchy", "spatial.region_tree"],
        &[DYNAMIC_AABB, RTREE],
        &[SAH_BVH, QUADTREE],
        &["对象数量", "移动比例", "屏幕空间误差", "TLAS/BLAS 分层"],
    ),
    profile!(
        "cad.geometry.intersection",
        "几何求交",
        "曲线、曲面、实体布尔的候选对生成和精确复核",
        &[Query::Intersection, Query::Range],
        Mutation::RefitOrRebuild,
        Correctness::Certified,
        &[
            "spatial.bounds_hierarchy",
            "parameter.curve",
            "parameter.surface",
            "numeric.certified_representation",
            "topology.boolean_set",
        ],
        &[
            SAH_BVH,
            CURVE_INTERVAL,
            SURFACE_PATCH,
            CERTIFIED_NUMERIC,
            BOOLEAN_SET,
        ],
        &[DYNAMIC_AABB],
        &["图元类型", "包围体紧致度", "区间误差", "退化接触"],
    ),
    profile!(
        "cad.point.nearest",
        "几何近邻",
        "捕捉、测量、投影和最近特征查询",
        &[Query::Nearest],
        Mutation::RefitOrRebuild,
        Correctness::Certified,
        &["spatial.nearest_metric"],
        &[KD_TREE],
        &[COVER_TREE],
        &["维数", "距离度量", "更新频率", "精确或近似"],
    ),
    profile!(
        "cad.pointcloud.approximate_retrieval",
        "点云与形状检索",
        "超大点云粗配准、描述子候选召回和交互式相似检索；候选必须进入精确复核",
        &[Query::Nearest, Query::Streaming],
        Mutation::RefitOrRebuild,
        Correctness::Approximate,
        &["spatial.approximate_nearest"],
        &[HNSW, IVF_PQ],
        &[RANDOMIZED_KD_FOREST],
        &[
            "recall@k",
            "近似距离比",
            "查询延迟分位数",
            "构建峰值内存",
            "索引大小",
            "随机种子",
            "精确复核预算",
        ],
    ),
    profile!(
        "cad.sketch.region",
        "草图区域",
        "二维窗口查询、曲线候选、封闭环和面域构造",
        &[Query::Range, Query::PointLocation, Query::Adjacency],
        Mutation::FullyDynamic,
        Correctness::TopologyPreserving,
        &[
            "spatial.region_tree",
            "spatial.point_location",
            "topology.planar_subdivision",
        ],
        &[QUADTREE, POINT_LOCATION, PLANAR_ARRANGEMENT],
        &[RTREE],
        &["图元尺度跨度", "交点密度", "环方向", "自交与重合"],
    ),
    profile!(
        "cad.surface.parameter_domain",
        "曲面参数域",
        "UV 裁剪环、奇异点、跨缝和参数点定位",
        &[Query::PointLocation, Query::Intersection],
        Mutation::RefitOrRebuild,
        Correctness::TopologyPreserving,
        &[
            "parameter.surface",
            "spatial.point_location",
            "spatial.interval_scan",
            "topology.planar_subdivision",
        ],
        &[
            SURFACE_PATCH,
            POINT_LOCATION,
            INTERVAL_TREE,
            PLANAR_ARRANGEMENT,
        ],
        &[],
        &["周期参数", "极点", "容差", "裁剪环嵌套"],
    ),
    profile!(
        "cad.brep.topology",
        "B-Rep 拓扑",
        "顶点、边、环、面、壳和非流形关联的增量维护",
        &[Query::Adjacency, Query::Connectivity],
        Mutation::FullyDynamic,
        Correctness::TopologyPreserving,
        &[
            "topology.brep_adjacency",
            "topology.nonmanifold_cell",
            "identity.stable_handle",
        ],
        &[BREP_ADJACENCY, RADIAL_CELL, STABLE_HANDLE],
        &[],
        &["流形性", "欧拉操作", "事务回滚", "稳定拓扑命名"],
    ),
    profile!(
        "cad.mesh.editing",
        "网格编辑",
        "局部折叠、分裂、翻边、邻域和边界遍历",
        &[Query::Adjacency, Query::Range],
        Mutation::FullyDynamic,
        Correctness::TopologyPreserving,
        &["mesh.connectivity", "spatial.bounds_hierarchy"],
        &[MESH_HALFEDGE, DYNAMIC_AABB],
        &[SAH_BVH],
        &["流形性", "属性插值", "局部重网格", "退化面"],
    ),
    profile!(
        "cad.volume.sparse",
        "稀疏体数据",
        "SDF、占据体素、布尔辅助和局部细化",
        &[Query::PointLocation, Query::Range, Query::Streaming],
        Mutation::FullyDynamic,
        Correctness::ConservativeBroadPhase,
        &[
            "geometry.implicit_volume",
            "spatial.voxel_field",
            "spatial.ordering",
        ],
        &[IMPLICIT_VOLUME, SPARSE_VOXEL, MORTON_ORDER],
        &[],
        &["活跃体素比例", "层级深度", "窄带宽度", "CPU/GPU 布局"],
    ),
    profile!(
        "cad.constraint.solve",
        "约束求解",
        "区域划分、结构秩、稀疏雅可比和局部重求解",
        &[Query::Connectivity, Query::SparseAlgebra],
        Mutation::FullyDynamic,
        Correctness::Certified,
        &[
            "constraint.bipartite_graph",
            "constraint.decomposition",
            "constraint.jacobian_pattern",
            "numeric.sparse_matrix",
            "numeric.block_system",
        ],
        &[
            INCIDENCE_GRAPH,
            DM,
            SPARSE_JACOBIAN,
            SPARSE_MATRIX,
            BLOCK_SYSTEM,
        ],
        &[],
        &["自由度块", "结构秩", "数值秩", "缩放与容差"],
    ),
    profile!(
        "cad.feature.history",
        "参数化历史",
        "特征依赖、抑制、重算、分支版本和脏传播",
        &[Query::Connectivity, Query::VersionedLookup],
        Mutation::Persistent,
        Correctness::TopologyPreserving,
        &[
            "graph.dependency",
            "graph.revision_cache",
            "identity.stable_handle",
            "identity.versioned_snapshot",
        ],
        &[FEATURE_DAG, REVISION_DAG, STABLE_HANDLE, VERSIONED_SNAPSHOT],
        &[],
        &["依赖扇出", "增量重算", "版本共享", "拓扑命名"],
    ),
    profile!(
        "cad.assembly.occurrence",
        "装配实例",
        "零部件实例树、引用、层级包围体和选择",
        &[Query::Connectivity, Query::Range, Query::VersionedLookup],
        Mutation::FullyDynamic,
        Correctness::TopologyPreserving,
        &[
            "assembly.occurrence_graph",
            "spatial.bounds_hierarchy",
            "identity.stable_handle",
        ],
        &[OCCURRENCE_GRAPH, DYNAMIC_AABB, STABLE_HANDLE],
        &[SAH_BVH],
        &["实例数量", "共享定义", "层级变换", "局部加载"],
    ),
    profile!(
        "cad.assembly.kinematics",
        "装配运动",
        "运动副、闭环、传动比、齿轮链条与时变驱动",
        &[Query::Connectivity, Query::SparseAlgebra],
        Mutation::FullyDynamic,
        Correctness::Certified,
        &[
            "constraint.kinematic_graph",
            "constraint.bipartite_graph",
            "constraint.jacobian_pattern",
            "numeric.sparse_matrix",
            "numeric.block_system",
        ],
        &[
            KINEMATIC_GRAPH,
            INCIDENCE_GRAPH,
            SPARSE_JACOBIAN,
            SPARSE_MATRIX,
            BLOCK_SYSTEM,
        ],
        &[],
        &["闭环数量", "驱动自由度", "速度/加速度级", "奇异位形"],
    ),
    profile!(
        "cad.revision.cache",
        "修订缓存",
        "几何、细分、质量属性和查询结果的依赖失效",
        &[Query::VersionedLookup, Query::Connectivity],
        Mutation::Persistent,
        Correctness::Certified,
        &[
            "graph.revision_cache",
            "graph.dependency",
            "identity.versioned_snapshot",
        ],
        &[REVISION_DAG, FEATURE_DAG, VERSIONED_SNAPSHOT],
        &[],
        &["修订粒度", "依赖键", "内存预算", "并行读一致性"],
    ),
    profile!(
        "cad.out_of_core.model",
        "超大模型",
        "按需装入、空间分页、范围扫描和缓存淘汰",
        &[Query::Streaming, Query::Range, Query::VersionedLookup],
        Mutation::OutOfCore,
        Correctness::ConservativeBroadPhase,
        &[
            "spatial.out_of_core",
            "spatial.ordering",
            "storage.paged_spatial",
            "identity.versioned_snapshot",
        ],
        &[
            PAGED_SPATIAL,
            MORTON_ORDER,
            STORAGE_PAGES,
            VERSIONED_SNAPSHOT,
        ],
        &[],
        &["页大小", "IO 延迟", "空间局部性", "事务边界"],
    ),
    profile!(
        "cad.parallel.build",
        "并行构建",
        "大规模索引、网格和场景层级的并行分块与合并",
        &[Query::Range, Query::Streaming],
        Mutation::RefitOrRebuild,
        Correctness::ConservativeBroadPhase,
        &[
            "spatial.ordering",
            "spatial.bounds_hierarchy",
            "mesh.multiresolution",
        ],
        &[MORTON_ORDER, SAH_BVH, MESH_MULTIRES],
        &[DYNAMIC_AABB],
        &["任务粒度", "确定性", "NUMA/GPU", "峰值内存"],
    ),
];

/// 按稳定标识查询工作负载画像。
#[must_use]
pub fn structure_workload_profile(id: &str) -> Option<&'static StructureWorkloadProfile> {
    RCMG_STRUCTURE_WORKLOAD_PROFILES
        .iter()
        .find(|profile| profile.id == id)
}

/// 查询依赖指定根结构族的全部工作负载。
pub fn structure_workloads_requiring(
    family_id: &str,
) -> impl Iterator<Item = &'static StructureWorkloadProfile> {
    RCMG_STRUCTURE_WORKLOAD_PROFILES
        .iter()
        .filter(move |profile| profile.requires_family(family_id))
}
