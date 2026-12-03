use alloc::string::String;
use alloc::vec::Vec;
use rcmg_core::RevisionId;

use crate::{ExactSubshapeKind, ExactSubshapeReference, ExactSubshapeReferenceError};

/// 跨重建稳定的精确子形身份。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExactPersistentSubshapeId {
    /// 所属特征、导入体或文档的稳定命名空间。
    pub namespace: String,
    /// 命名空间内稳定语义名称。
    pub name: String,
    /// 同名语义子形发生不可等价替换时递增的代数。
    pub generation: u64,
    /// 子形拓扑维度。
    pub kind: ExactSubshapeKind,
}

impl ExactPersistentSubshapeId {
    /// 创建持久子形身份。
    pub fn new(
        namespace: impl Into<String>,
        name: impl Into<String>,
        generation: u64,
        kind: ExactSubshapeKind,
    ) -> Self {
        Self {
            namespace: namespace.into(),
            name: name.into(),
            generation,
            kind,
        }
    }
}

/// 名称表中的持久身份及其几何签名引用。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactNamedSubshape {
    /// 持久身份。
    pub id: ExactPersistentSubshapeId,
    /// 当前 revision 内的签名引用。
    pub reference: ExactSubshapeReference,
}

/// 当前 revision 内一个完整 B-Rep 子形的稳定拓扑槽位。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ExactTopologySlot {
    /// 子形种类。
    pub kind: ExactSubshapeKind,
    /// 对应权威拓扑容器中的索引。
    pub index: usize,
}

impl ExactTopologySlot {
    /// 创建类型化拓扑槽位。
    pub const fn new(kind: ExactSubshapeKind, index: usize) -> Self {
        Self { kind, index }
    }
}

/// 名称表使用的定位后端。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactSubshapeLocator {
    /// 通过局部几何与邻接签名跨重建解析，当前支持 V/E/F。
    Signature(ExactSubshapeReference),
    /// 通过当前 revision 权威拓扑容器的稳定槽位定位。
    TopologySlot(ExactTopologySlot),
}

impl ExactSubshapeLocator {
    /// 返回 locator 表达的子形种类。
    pub const fn kind(&self) -> ExactSubshapeKind {
        match self {
            Self::Signature(reference) => reference.kind,
            Self::TopologySlot(slot) => slot.kind,
        }
    }
}

/// 一条显式子形演化关系。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactLineageRelation {
    /// 语义和几何均保持，可沿用持久名称。
    Preserved,
    /// 单一来源被修改为单一结果。
    Modified,
    /// 单一来源分裂为多个结果。
    Split,
    /// 多个来源合并为单一结果。
    Merged,
    /// 结果没有前代，由当前特征生成。
    Generated,
    /// 来源被删除且没有结果。
    Deleted,
}

/// 一条可审计的来源到结果演化记录。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactSubshapeLineage {
    /// 来源 revision 中的持久身份。
    pub sources: Vec<ExactPersistentSubshapeId>,
    /// 目标 revision 中的持久身份。
    pub results: Vec<ExactPersistentSubshapeId>,
    /// 演化语义。
    pub relation: ExactLineageRelation,
}

/// 单个持久引用经过迁移后的结果。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactMigrationResolution {
    /// 唯一后继。
    Unique(ExactPersistentSubshapeId),
    /// 来源分裂为多个可追踪后继。
    Split(Vec<ExactPersistentSubshapeId>),
    /// 来源被显式删除。
    Deleted,
    /// 迁移图没有记录该来源。
    Missing,
    /// 非法迁移图为同一来源提供了冲突记录。
    Ambiguous(Vec<ExactPersistentSubshapeId>),
}

/// 名称表构造或解析错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactTopologyNameError {
    /// 命名空间或名称为空。
    EmptyName,
    /// 持久身份种类与签名引用种类不一致。
    KindMismatch,
    /// 同一 revision 重复登记持久身份。
    DuplicateIdentity(ExactPersistentSubshapeId),
    /// 持久身份不存在。
    MissingIdentity(ExactPersistentSubshapeId),
    /// 当前身份使用拓扑槽位，不能执行几何签名专用查询。
    SignatureUnavailable(ExactPersistentSubshapeId),
    /// 拓扑槽位超出对应权威容器，或当前拓扑尚无该种类容器。
    InvalidTopologySlot(ExactTopologySlot),
    /// 子形引用捕获或解析失败。
    Reference(ExactSubshapeReferenceError),
}

impl From<ExactSubshapeReferenceError> for ExactTopologyNameError {
    fn from(value: ExactSubshapeReferenceError) -> Self {
        Self::Reference(value)
    }
}

/// 迁移图完整性问题类型。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactTopologyMigrationIssueKind {
    /// 来源和目标 revision 相同。
    SameRevision,
    /// 来源名称表 revision 与迁移图声明不一致。
    SourceRevisionMismatch {
        /// 迁移图声明。
        expected: RevisionId,
        /// 名称表实际 revision。
        actual: RevisionId,
    },
    /// 目标名称表 revision 与迁移图声明不一致。
    TargetRevisionMismatch {
        /// 迁移图声明。
        expected: RevisionId,
        /// 名称表实际 revision。
        actual: RevisionId,
    },
    /// 演化关系的来源/结果基数不符合语义。
    InvalidCardinality,
    /// 来源名称表没有对应身份。
    MissingSource(ExactPersistentSubshapeId),
    /// 目标名称表没有对应身份。
    MissingResult(ExactPersistentSubshapeId),
    /// 同一来源被多条记录消费。
    DuplicateSource(ExactPersistentSubshapeId),
    /// 同一目标被非合并关系重复生成。
    DuplicateResult(ExactPersistentSubshapeId),
    /// 来源名称没有任何演化记录。
    UnmappedSource(ExactPersistentSubshapeId),
    /// 目标名称没有生成来源或 Generated 记录。
    UntrackedResult(ExactPersistentSubshapeId),
    /// 演化两端子形种类不同。
    KindMismatch,
    /// 目标 generation 小于来源 generation。
    GenerationRegression,
    /// Preserved 关系改变了持久身份。
    PreservedIdentityChanged,
}

/// 一条迁移图诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExactTopologyMigrationIssue {
    /// 记录位置；全局问题使用 `None`。
    pub record_index: Option<usize>,
    /// 问题类型和关联身份。
    pub kind: ExactTopologyMigrationIssueKind,
}

/// 迁移图完整性报告。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExactTopologyMigrationValidationReport {
    /// 全部错误。
    pub issues: Vec<ExactTopologyMigrationIssue>,
}

impl ExactTopologyMigrationValidationReport {
    /// 没有发现问题时返回真。
    pub fn is_valid(&self) -> bool {
        self.issues.is_empty()
    }
}

/// 多阶段迁移组合错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactMigrationCompositionError {
    /// 第一段目标 revision 与第二段来源 revision 不一致。
    RevisionBoundary {
        /// 第一段目标 revision。
        first_target: RevisionId,
        /// 第二段来源 revision。
        second_source: RevisionId,
    },
    /// 第一段迁移图无效。
    InvalidFirst(ExactTopologyMigrationValidationReport),
    /// 第二段迁移图无效。
    InvalidSecond(ExactTopologyMigrationValidationReport),
    /// 组合结果未通过完整性验证。
    InvalidComposition(ExactTopologyMigrationValidationReport),
}
