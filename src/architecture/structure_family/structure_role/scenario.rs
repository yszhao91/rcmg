//! 专业 CAD 工作负载需要的复合结构职责。

use super::types::StructureRole as R;

/// 需要多个结构族协作完成的专业场景。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StructureScenario {
    /// 二维草图几何与尺寸约束求解。
    SketchConstraintSolve,
    /// 草图闭合区域识别与选择。
    SketchRegionSelection,
    /// 参数曲面求交与裁剪。
    SurfaceIntersection,
    /// 精确实体布尔运算。
    SolidBoolean,
    /// 隐式体建模与集合运算。
    ImplicitModeling,
    /// 曲面自适应离散。
    AdaptiveTessellation,
    /// 非流形和退化网格修复。
    MeshRepair,
    /// 装配运动副和传动机构求解。
    DynamicMechanism,
    /// 连续碰撞和首次接触计算。
    ContinuousCollision,
    /// 大规模产品装配加载与查询。
    LargeAssembly,
    /// 大规模点云邻近和范围处理。
    PointCloudProcessing,
    /// 工程图投影、遮挡和关联追踪。
    DrawingProjection,
    /// 参数化特征依赖重算。
    FeatureRecompute,
    /// 多版本协同编辑与合并。
    VersionedCollaboration,
    /// AI 命令计划的事务执行。
    AiCommandTransaction,
}

/// 一个场景的必需职责和可选加速职责。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureScenarioDescriptor {
    /// 场景稳定枚举值。
    pub scenario: StructureScenario,
    /// 场景可交付必须具备的职责。
    pub required_roles: &'static [R],
    /// 能提升性能或规模但不阻塞交付的职责。
    pub optional_roles: &'static [R],
    /// 各职责在场景中的专业组合规则。
    pub composition_rule: &'static str,
}

/// 专业 CAD 场景的结构协同目录。
pub static RCMG_STRUCTURE_SCENARIO_CATALOG: &[StructureScenarioDescriptor] = &[
    StructureScenarioDescriptor {
        scenario: StructureScenario::SketchConstraintSolve,
        required_roles: &[
            R::ConstraintIncidence,
            R::ConstraintDecomposition,
            R::SparseAssembly,
            R::SparseFactorization,
            R::StableObjectIdentity,
        ],
        optional_roles: &[
            R::EliminationOrdering,
            R::GraphTraversal,
            R::VersionedSnapshot,
        ],
        composition_rule: "文档身份映射、结构分解、稀疏装配和数值求解必须分层，诊断结果反向映射到稳定对象。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::SketchRegionSelection,
        required_roles: &[
            R::OrthogonalRange,
            R::PointLocation,
            R::ParameterSpaceIndex,
            R::DynamicConnectivity,
            R::StableObjectIdentity,
        ],
        optional_roles: &[R::IntervalQuery, R::SpatialSubdivision],
        composition_rule: "范围索引只生成候选，区域命中由平面拓扑点定位判定，连接变化增量更新区域身份。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::SurfaceIntersection,
        required_roles: &[
            R::CertifiedScalar,
            R::StaticBroadPhase,
            R::ParameterSpaceIndex,
            R::IntervalQuery,
            R::StableObjectIdentity,
        ],
        optional_roles: &[R::SpatialSubdivision, R::NearestNeighbour],
        composition_rule: "三维包围结构负责 patch 候选，区间与认证数值负责根隔离，最终曲线在双方参数域一致裁剪。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::SolidBoolean,
        required_roles: &[
            R::CertifiedScalar,
            R::StaticBroadPhase,
            R::ExactSolidTopology,
            R::BooleanSet,
            R::ParameterSpaceIndex,
            R::StableObjectIdentity,
        ],
        optional_roles: &[
            R::PointLocation,
            R::SpatialSubdivision,
            R::VersionedSnapshot,
        ],
        composition_rule: "候选检测、精确求交、集合分类、拓扑重建和身份传递是独立阶段，不允许由单个 BVH 查询替代。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::ImplicitModeling,
        required_roles: &[
            R::CertifiedScalar,
            R::VolumetricField,
            R::SpatialSubdivision,
            R::BooleanSet,
            R::StableObjectIdentity,
        ],
        optional_roles: &[
            R::StaticBroadPhase,
            R::ProgressiveMesh,
            R::ParallelWorkQueue,
        ],
        composition_rule: "隐式表达式负责集合语义，稀疏体场负责局部采样，认证区间负责分类；网格仅是派生显示结果。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::AdaptiveTessellation,
        required_roles: &[
            R::ParameterSpaceIndex,
            R::SpatialSubdivision,
            R::SurfaceAdjacency,
        ],
        optional_roles: &[
            R::ProgressiveMesh,
            R::StaticBroadPhase,
            R::ParallelWorkQueue,
        ],
        composition_rule: "参数域误差驱动细分并共享边界采样，输出邻接一致网格；显示层可另建 meshlet 或渐进层次。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::MeshRepair,
        required_roles: &[
            R::CertifiedScalar,
            R::SurfaceAdjacency,
            R::NonManifoldAdjacency,
            R::DynamicConnectivity,
            R::StableObjectIdentity,
        ],
        optional_roles: &[R::StaticBroadPhase, R::PointLocation, R::VersionedSnapshot],
        composition_rule: "修复中间态按非流形结构保存，连接分量、相交候选和方向认证分开处理，提交时再收敛目标拓扑。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::DynamicMechanism,
        required_roles: &[
            R::AssemblyOccurrence,
            R::ConstraintIncidence,
            R::ConstraintDecomposition,
            R::SparseAssembly,
            R::SparseFactorization,
            R::DynamicBroadPhase,
        ],
        optional_roles: &[
            R::TemporalSpatialIndex,
            R::EliminationOrdering,
            R::ParallelWorkQueue,
        ],
        composition_rule: "运动副与传动关系保持图语义，数值阶段展开为块系统，动态空间索引只负责碰撞和接触候选。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::ContinuousCollision,
        required_roles: &[
            R::DynamicBroadPhase,
            R::TemporalSpatialIndex,
            R::CertifiedScalar,
        ],
        optional_roles: &[R::IntervalQuery, R::ParallelWorkQueue, R::StaticBroadPhase],
        composition_rule: "时间包围层次产生候选，区间根隔离和认证谓词确定首次接触，离散 broad-phase 不能冒充 CCD。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::LargeAssembly,
        required_roles: &[
            R::AssemblyOccurrence,
            R::StableObjectIdentity,
            R::OutOfCoreIndex,
            R::StaticBroadPhase,
            R::VersionedSnapshot,
        ],
        optional_roles: &[
            R::DynamicBroadPhase,
            R::GraphTraversal,
            R::ProgressiveMesh,
            R::ParallelWorkQueue,
        ],
        composition_rule: "产品结构、空间索引、显示层次和版本存储各自独立，按 occurrence 流式装载而不是复制零件定义。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::PointCloudProcessing,
        required_roles: &[
            R::NearestNeighbour,
            R::OrthogonalRange,
            R::SpatialSubdivision,
            R::OutOfCoreIndex,
        ],
        optional_roles: &[
            R::ProgressiveMesh,
            R::ParallelWorkQueue,
            R::StreamingSequence,
        ],
        composition_rule: "按维度、度量、误差和驻留预算分别选择邻近、范围、层次及外存后端，不存在通用 KD-tree 配置。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::DrawingProjection,
        required_roles: &[
            R::ExactSolidTopology,
            R::StaticBroadPhase,
            R::GraphTraversal,
            R::StableObjectIdentity,
        ],
        optional_roles: &[R::PointLocation, R::OrthogonalRange, R::ParallelWorkQueue],
        composition_rule: "投影候选、遮挡分类、拓扑线型和源实体追踪分离，工程图元素保持到模型对象的稳定引用。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::FeatureRecompute,
        required_roles: &[
            R::GraphTraversal,
            R::StableObjectIdentity,
            R::VersionedSnapshot,
            R::ExactSolidTopology,
        ],
        optional_roles: &[
            R::DynamicConnectivity,
            R::ParallelWorkQueue,
            R::OutOfCoreIndex,
        ],
        composition_rule: "特征依赖图决定失效范围，事务快照承载重算，拓扑命名映射负责引用迁移，失败不污染已提交模型。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::VersionedCollaboration,
        required_roles: &[
            R::StableObjectIdentity,
            R::VersionedSnapshot,
            R::StreamingSequence,
            R::GraphTraversal,
        ],
        optional_roles: &[R::OutOfCoreIndex, R::DynamicConnectivity],
        composition_rule: "对象身份、版本因果图、命令日志和领域对象图分离；合并结果通过事务重算验证而不是文本拼接。",
    },
    StructureScenarioDescriptor {
        scenario: StructureScenario::AiCommandTransaction,
        required_roles: &[
            R::StableObjectIdentity,
            R::VersionedSnapshot,
            R::GraphTraversal,
            R::StreamingSequence,
        ],
        optional_roles: &[R::ConstraintDecomposition, R::AssemblyOccurrence],
        composition_rule: "AI 只提交可审计命令计划；执行前解析稳定引用并建立快照，失败整体回滚，结果记录可重放日志。",
    },
];

/// 查询一个复合结构场景。
pub fn structure_scenario(
    scenario: StructureScenario,
) -> Option<&'static StructureScenarioDescriptor> {
    RCMG_STRUCTURE_SCENARIO_CATALOG
        .iter()
        .find(|descriptor| descriptor.scenario == scenario)
}
