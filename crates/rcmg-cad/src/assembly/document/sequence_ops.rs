use core::fmt;

use crate::assembly::{
    AssemblySequence, AssemblySequenceDirection, AssemblySequenceId,
};

use super::Assembly;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// 装配文档管理工艺序列时的错误。
pub enum AssemblySequenceDocumentError {
    /// 待登记序列的稳定标识已存在。
    DuplicateId(AssemblySequenceId),
    /// 指定稳定标识的序列不存在。
    NotFound(AssemblySequenceId),
}

impl fmt::Display for AssemblySequenceDocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(formatter, "装配序列 ID 重复: {}", id.raw()),
            Self::NotFound(id) => write!(formatter, "装配序列不存在: {}", id.raw()),
        }
    }
}

impl Assembly {
    /// 创建并登记装配工艺序列。
    pub fn create_sequence(
        &mut self,
        name: impl Into<alloc::string::String>,
        direction: AssemblySequenceDirection,
    ) -> AssemblySequenceId {
        let id = AssemblySequenceId::new(self.next_sequence_id.max(1));
        self.next_sequence_id = id.raw().saturating_add(1);
        self.sequences.insert(id, AssemblySequence::new(id, name, direction));
        id
    }

    /// 按稳定标识查询装配工艺序列。
    pub fn sequence(&self, id: AssemblySequenceId) -> Option<&AssemblySequence> {
        self.sequences.get(&id)
    }

    /// 按稳定标识可变查询装配工艺序列。
    pub fn sequence_mut(&mut self, id: AssemblySequenceId) -> Option<&mut AssemblySequence> {
        self.sequences.get_mut(&id)
    }

    /// 从文档移除并返回指定装配工艺序列。
    pub fn remove_sequence(
        &mut self,
        id: AssemblySequenceId,
    ) -> Result<AssemblySequence, AssemblySequenceDocumentError> {
        self.sequences
            .remove(&id)
            .ok_or(AssemblySequenceDocumentError::NotFound(id))
    }

    pub(crate) fn restore_sequence(
        &mut self,
        sequence: AssemblySequence,
    ) -> Result<(), AssemblySequenceDocumentError> {
        let id = sequence.id;
        if self.sequences.contains_key(&id) {
            return Err(AssemblySequenceDocumentError::DuplicateId(id));
        }
        self.sequences.insert(id, sequence);
        self.next_sequence_id = self.next_sequence_id.max(id.raw().saturating_add(1));
        Ok(())
    }
}
