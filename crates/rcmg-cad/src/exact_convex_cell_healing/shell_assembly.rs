//! 连通边界不等于连通材料：复用统一壳包含分类和奇偶层实体装配。
use super::ConvexCellHealingError;
use alloc::vec::Vec;
use rcmg_topo::{BRepTopology, ShellId};

pub(super) fn assemble(topology: &mut BRepTopology) -> Result<(), ConvexCellHealingError> {
    let shells = (0..topology.shells.len()).map(ShellId).collect::<Vec<_>>();
    // 只有一个闭壳时不需要两两空间分类，仍由同一个装配Owner建立实体。
    let relations = if shells.len() > 1 {
        crate::classify_shell_containment(
            topology,
            &shells,
            crate::ExactShellClassifierOptions::default(),
        )
        .map_err(ConvexCellHealingError::ShellClassification)?
    } else {
        Vec::new()
    };
    crate::assemble_nested_shells(topology, &shells, &relations)
        .map_err(ConvexCellHealingError::ShellAssembly)?;
    Ok(())
}
