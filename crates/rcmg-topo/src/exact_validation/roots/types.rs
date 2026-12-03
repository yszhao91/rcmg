use super::super::ExactTopologyEntity as Entity;
use super::incidence::Layout;
use crate::ShellId;
use alloc::vec::Vec;
use core::fmt;

/// 顶层根的精确所有权错误；不丢弃其它拓扑验证器诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactBRepRootError {
    /// 模型整体或pcurve不是可独立拥有的几何元素。
    InvalidRootKind(Entity),
    /// 引用不在对应稠密表中。
    MissingElement(Entity),
    /// 同一顶层元素重复声明。
    DuplicateRoot(Entity),
    /// 根仍有上级所有者；不能同时声明祖先与后代。
    RedundantRoot(Entity),
    /// 没有上级所有者的元素未声明为根。
    MissingRoot(Entity),
    /// 闭壳不能作为无实体拥有的根，不能借此绕过实体审核。
    ClosedShellWithoutSolid(ShellId),
    /// 元素或关联数量超出usize。
    SizeOverflow,
}

impl fmt::Display for ExactBRepRootError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "精确来源根所有权无效: {self:?}")
    }
}

/// 一次线性根所有权分析的实际访问规模，不代表几何审核复杂度。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactBRepRootStats {
    /// 所有维度元素总数。
    pub nodes: usize,
    /// 实际扫描的父→子关联出现次数，含合法共享后代。
    pub incidences: usize,
}

/// 已证明规范的顶层根及只读常量时间成员资格。
#[derive(Debug, Clone)]
pub struct ExactBRepRootOwnership {
    pub(super) roots: Vec<Entity>,
    pub(super) declared: Vec<bool>,
    pub(super) layout: Layout,
    pub(super) stats: ExactBRepRootStats,
}

impl ExactBRepRootOwnership {
    /// 返回声明顺序的合法根；不序列化为额外作者副本。
    pub fn roots(&self) -> &[Entity] {
        &self.roots
    }
    /// 仅明确根允许没有更高维owner；其它Orphan绝不能被降级。
    pub fn is_root(&self, entity: Entity) -> bool {
        self.layout
            .slot(entity)
            .is_ok_and(|slot| self.declared[slot])
    }
    /// 返回本次所有权分析规模。
    pub fn stats(&self) -> ExactBRepRootStats {
        self.stats
    }
}
