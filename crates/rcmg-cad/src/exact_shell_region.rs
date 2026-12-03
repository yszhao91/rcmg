//! 多闭壳解析区域的材料奇偶分类。

extern crate alloc;

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, ShellId};

use crate::{
    AnalyticFacePreparationCache, ExactShellClassifierError, ExactShellClassifierOptions,
    ExactShellPointLocation, PreparedAnalyticShell,
};

/// 由互不相交闭壳组成的正则材料区域。
///
/// 穿过每个闭壳都会切换一次材料状态，因此奇数层为材料，偶数层为空域。该规则不
/// 依赖壳朝向，可同时表示分离实体、孔、空腔和多层嵌套区域。
#[derive(Debug, Clone)]
pub struct PreparedAnalyticRegion {
    shells: Vec<PreparedAnalyticShell>,
}

impl PreparedAnalyticRegion {
    /// 预处理指定闭壳，并验证它们没有相交或容差接触。
    pub fn from_topology(
        topology: &BRepTopology,
        shell_ids: &[ShellId],
        options: ExactShellClassifierOptions,
    ) -> Result<Self, ExactShellClassifierError> {
        let mut cache = AnalyticFacePreparationCache::default();
        Self::from_topology_with_cache(topology, shell_ids, options, &mut cache)
    }

    /// 使用共享面准备缓存预处理指定闭壳。
    pub fn from_topology_with_cache(
        topology: &BRepTopology,
        shell_ids: &[ShellId],
        options: ExactShellClassifierOptions,
        cache: &mut AnalyticFacePreparationCache,
    ) -> Result<Self, ExactShellClassifierError> {
        if shell_ids.is_empty() {
            return Err(ExactShellClassifierError::InvalidInput);
        }
        let shells = shell_ids
            .iter()
            .map(|shell_id| {
                PreparedAnalyticShell::from_topology_with_cache(topology, *shell_id, options, cache)
            })
            .collect::<Result<Vec<_>, _>>()?;
        crate::exact_shell_classifier::classify_prepared_shell_containment(topology, &shells)?;
        Ok(Self { shells })
    }

    /// 返回区域包含的闭壳数量。
    pub fn shell_count(&self) -> usize {
        self.shells.len()
    }

    /// 使用材料奇偶规则分类空间点。
    pub fn classify_point(
        &self,
        point: XYZ<f32>,
    ) -> Result<ExactShellPointLocation, ExactShellClassifierError> {
        let mut inside_count = 0_usize;
        for shell in &self.shells {
            match shell.classify_point(point)? {
                ExactShellPointLocation::Inside => inside_count += 1,
                ExactShellPointLocation::Outside => {}
                ExactShellPointLocation::Boundary => {
                    return Ok(ExactShellPointLocation::Boundary);
                }
            }
        }
        Ok(if inside_count % 2 == 1 {
            ExactShellPointLocation::Inside
        } else {
            ExactShellPointLocation::Outside
        })
    }
}
