//! 选择性反裁剪入口与契约校验。

use alloc::collections::BTreeSet;

use rcmg_topo::BRepTopology;

use crate::exact_surface_untrim::ExactSurfaceUntrimResult;

use super::copy::copy_selected_faces;
use super::model::{ExactSelectiveUntrimError, ExactSurfaceInnerTrimSelection};

/// 只移除明确选择的内部裁剪环，并保留同一面上的其他孔洞。
pub fn remove_selected_inner_trims(
    source_name: &str,
    source: &BRepTopology,
    selections: &[ExactSurfaceInnerTrimSelection],
) -> Result<ExactSurfaceUntrimResult, ExactSelectiveUntrimError> {
    if source_name.trim().is_empty() || source.validate().is_err() || selections.is_empty() {
        return Err(ExactSelectiveUntrimError::InvalidInput);
    }
    validate_selections(source, selections)?;
    if selections
        .iter()
        .all(|selection| selection.removed_inner_loops.is_empty())
    {
        return Err(ExactSelectiveUntrimError::NoLoopSelected);
    }
    copy_selected_faces(source_name, source, selections)
}

fn validate_selections(
    source: &BRepTopology,
    selections: &[ExactSurfaceInnerTrimSelection],
) -> Result<(), ExactSelectiveUntrimError> {
    let mut faces = BTreeSet::new();
    let mut loops = BTreeSet::new();
    for selection in selections {
        if !faces.insert(selection.face) {
            return Err(ExactSelectiveUntrimError::DuplicateFace(selection.face));
        }
        let face = source
            .faces
            .get(selection.face.0)
            .ok_or(ExactSelectiveUntrimError::MissingFace(selection.face))?;
        for loop_id in &selection.removed_inner_loops {
            if !loops.insert(*loop_id) {
                return Err(ExactSelectiveUntrimError::DuplicateLoop(*loop_id));
            }
            if !face.inner_loops.contains(loop_id) {
                return Err(ExactSelectiveUntrimError::LoopOutsideFace {
                    face: selection.face,
                    loop_id: *loop_id,
                });
            }
        }
    }
    Ok(())
}
