//! 质量积分的数值预算与闭壳准入；不改变输入拓扑。

extern crate alloc;
use super::{ExactMassPropertiesError, ExactMassPropertiesOptions};
use alloc::collections::BTreeSet;
use rcmg_topo::BRepTopology;

pub(super) fn validate_options(
    options: ExactMassPropertiesOptions,
) -> Result<(), ExactMassPropertiesError> {
    if !options.chord_tolerance.is_finite() || options.chord_tolerance <= 0.0 {
        return Err(ExactMassPropertiesError::InvalidOptions(
            "弦高容差必须是有限正数",
        ));
    }
    if options.max_curve_depth == 0 || options.max_curve_depth > 32 {
        return Err(ExactMassPropertiesError::InvalidOptions(
            "曲线细分深度必须在 1..=32",
        ));
    }
    if !options.volume_tolerance.is_finite() || options.volume_tolerance <= 0.0 {
        return Err(ExactMassPropertiesError::InvalidOptions(
            "体积容差必须是有限正数",
        ));
    }
    Ok(())
}

pub(super) fn validate_closed_solid(
    topology: &BRepTopology,
) -> Result<(), ExactMassPropertiesError> {
    if topology.solids.is_empty() {
        return Err(ExactMassPropertiesError::NotClosedSolid);
    }
    let mut faces = BTreeSet::new();
    for solid in &topology.solids {
        for shell_id in core::iter::once(&solid.outer_shell).chain(solid.inner_shells.iter()) {
            let shell = topology
                .shells
                .get(shell_id.0)
                .ok_or(ExactMassPropertiesError::NotClosedSolid)?;
            if !shell.closed {
                return Err(ExactMassPropertiesError::NotClosedSolid);
            }
            for face in &shell.faces {
                if !faces.insert(face.0) {
                    return Err(ExactMassPropertiesError::NotClosedSolid);
                }
            }
        }
    }
    if faces.len() != topology.faces.len() {
        return Err(ExactMassPropertiesError::NotClosedSolid);
    }
    Ok(())
}
