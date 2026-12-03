//! 同一prepare规划Owner的只读出口；不追加、不复制匹配逻辑、不克隆作者。
use super::*;

/// 只读规划显式Frame的区域装配，复用正式发布的完整资格、预算和身份匹配。
/// 返回created_*是若正式追加时的预期槽位；调用前它们不是已存在的实体。
/// 本函数不证明Arrangement已原子化，不能据ownerNone填旧void或跳过旧隐式切点。
pub fn plan_planar_brep_regions_with_frames(
    topology: &BRepTopology,
    previous_faces: &[FaceId],
    regions: &[PlanarBRepRegion],
    frames: &[PlanarBRepRegionFrame],
    max_entries: usize,
    tolerance: f32,
) -> Result<PlanarBRepRegionAssembly, PlanarBRepRegionError> {
    Ok(with_frames(
        topology,
        previous_faces,
        regions,
        frames,
        max_entries,
        tolerance,
    )?
    .report)
}

pub(super) fn with_frames(
    topology: &BRepTopology,
    previous_faces: &[FaceId],
    regions: &[PlanarBRepRegion],
    frames: &[PlanarBRepRegionFrame],
    max_entries: usize,
    tolerance: f32,
) -> Result<prepare::Plan, PlanarBRepRegionError> {
    if !tolerance.is_finite() || tolerance <= 0. {
        return Err(PlanarBRepRegionError::InvalidPCurve);
    }
    prepare::build(
        topology,
        previous_faces,
        regions,
        frames.iter().copied(),
        max_entries,
        Some(tolerance),
    )
}
