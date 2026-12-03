//! RCMG 结构工作负载画像。
//!
//! 画像只描述问题，不依赖具体 crate 或实现类型。策略层可据此在多个
//! 后端之间选择，算法实现也可以被多个画像复用。

/// 查询的主要形态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureQueryShape {
    /// 包围盒、包围球或视锥范围查询。
    Range,
    /// 最近邻或 K 近邻查询。
    Nearest,
    /// 射线、曲线或扫掠体求交。
    Intersection,
    /// 点定位、单元定位或参数域定位。
    PointLocation,
    /// 邻接、关联和局部星形遍历。
    Adjacency,
    /// 连通分量、可达性和依赖传播。
    Connectivity,
    /// 稀疏消元、匹配和分解。
    SparseAlgebra,
    /// 版本、稳定标识与历史查询。
    VersionedLookup,
    /// 顺序扫描、分块流送与外存查询。
    Streaming,
}

/// 数据更新模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureMutationPattern {
    /// 构建后不再修改。
    Static,
    /// 读多写少，允许批量重建。
    RefitOrRebuild,
    /// 高频插入、删除和局部更新。
    FullyDynamic,
    /// 追加新版本并保留旧版本。
    Persistent,
    /// 数据规模超过内存，按块装入和淘汰。
    OutOfCore,
}

/// 数值与拓扑正确性要求。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StructureCorrectnessClass {
    /// 允许近似结果，调用方必须显式声明误差界。
    Approximate,
    /// 候选生成可保守近似，最终结果必须精确复核。
    ConservativeBroadPhase,
    /// 结果必须满足鲁棒谓词或认证区间要求。
    Certified,
    /// 必须同时保持几何结果和拓扑不变量。
    TopologyPreserving,
}

/// 结构后端候选，不代表该后端已经实现。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureBackendCandidate {
    /// 稳定后端标识或后端类别标识。
    pub backend_id: &'static str,
    /// 后端在根结构目录中的唯一所属族。
    pub family_id: &'static str,
    /// 最适合该画像的原因。
    pub strength: &'static str,
    /// 选择该后端前必须检查的限制。
    pub limitation: &'static str,
}

/// 一个专业工作负载对数据结构的完整需求描述。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StructureWorkloadProfile {
    /// 稳定画像标识，供 CAD、CLI 和诊断接口引用。
    pub id: &'static str,
    /// 人类可读的问题域。
    pub domain: &'static str,
    /// 该画像解决的具体问题。
    pub problem: &'static str,
    /// 主要查询形态。
    pub query_shapes: &'static [StructureQueryShape],
    /// 数据更新模型。
    pub mutation: StructureMutationPattern,
    /// 正确性要求。
    pub correctness: StructureCorrectnessClass,
    /// 必须由根结构目录覆盖的结构族。
    pub required_family_ids: &'static [&'static str],
    /// 优先评估的后端，按一般适用性排序。
    pub preferred_backends: &'static [StructureBackendCandidate],
    /// 优先后端不可用时的显式退化方案。
    pub fallback_backends: &'static [StructureBackendCandidate],
    /// 策略层做最终选择时必须纳入的因素。
    pub selection_factors: &'static [&'static str],
}

impl StructureWorkloadProfile {
    /// 判断画像是否依赖指定根结构族。
    #[must_use]
    pub fn requires_family(&self, family_id: &str) -> bool {
        self.required_family_ids.contains(&family_id)
    }

    /// 返回所有优先和退化后端，保持声明顺序。
    pub fn backend_candidates(&self) -> impl Iterator<Item = &'static StructureBackendCandidate> {
        self.preferred_backends
            .iter()
            .chain(self.fallback_backends.iter())
    }
}
