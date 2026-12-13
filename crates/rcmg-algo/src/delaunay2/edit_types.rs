//! 更新回执区分真实局部改图、纯来源修改与完整重建。
use rcmg_core::revision::RevisionId;

/// 实际提交路径，不把重建伪装成局部操作。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DelaunayEditMode {
    /// 原身份及坐标位模式均未变化。
    Unchanged,
    /// 只改重复位置的来源或原始±0位模式，几何图不变。
    SourcesOnly,
    /// 同一后端真实插入/删除；删除不跨过后端内部取消点。
    Local,
    /// 高星形度触发完整候选重建，成功后替换。
    Rebuilt,
}
/// 一次原身份编辑的实际回执。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DelaunayEditReport {
    /// 采用的更新路径。
    pub mode: DelaunayEditMode,
    /// 提交前修订。
    pub before: RevisionId,
    /// 提交后修订；无变化时相等。
    pub after: RevisionId,
    /// 可取消公开工作项，不是后端谓词数或时间上限。
    pub work_units: usize,
    /// 要删除旧站点的连接度；不删除站点时为0，不遍历无关邻域。
    pub old_degree: usize,
}
