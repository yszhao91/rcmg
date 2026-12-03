use super::{ExactBRepCommitError, ExactBRepCommitReport, ExactBRepCounts};
use crate::{BRepTopology, ExactBRepValidationOptions, validate_exact_brep};

/// 基于隔离完整快照的精确 B-Rep 原子事务。
///
/// 当前使用 eager clone 保证语义正确；调用接口不依赖具体持久容器实现。
pub struct ExactBRepTransaction<'a> {
    target: &'a mut BRepTopology,
    working: BRepTopology,
    options: ExactBRepValidationOptions,
}

impl<'a> ExactBRepTransaction<'a> {
    /// 创建隔离工作副本。
    pub fn begin(target: &'a mut BRepTopology, options: ExactBRepValidationOptions) -> Self {
        Self {
            working: target.clone(),
            target,
            options,
        }
    }

    /// 只读访问工作副本。
    pub fn topology(&self) -> &BRepTopology {
        &self.working
    }

    /// 修改工作副本。
    pub fn topology_mut(&mut self) -> &mut BRepTopology {
        &mut self.working
    }

    /// 完整验证并原子替换目标拓扑。
    pub fn commit(self) -> Result<ExactBRepCommitReport, ExactBRepCommitError> {
        let validation = validate_exact_brep(&self.working, self.options);
        if !validation.is_valid() {
            return Err(ExactBRepCommitError::InvalidTopology(validation));
        }
        let before = ExactBRepCounts::from_topology(self.target);
        let after = ExactBRepCounts::from_topology(&self.working);
        *self.target = self.working;
        Ok(ExactBRepCommitReport {
            before,
            after,
            validation,
        })
    }
}
