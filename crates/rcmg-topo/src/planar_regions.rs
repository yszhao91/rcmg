//! 已认证平面DCEL区域到同一BRep的装配Owner；不做求交或领域作者命名。
mod frames;
mod plan;
mod prepare;
pub use plan::plan_planar_brep_regions_with_frames;
mod reuse;
#[cfg(test)]
mod tests;
mod types;
use crate::{BRepTopology, FaceId, FaceOrientation, SurfaceGeometry};
pub use types::*;

/// 在调用者已持有的原子候选上装配所有有界区域；不克隆整源，不改V/E/native几何。
/// 先完整预检/规划再追加；错误发生在写入前。旧Face/Loop暂保留，调用者须在同一
/// 事务里用真实区域归属更新Shell/roots，再沿唯一显式根压实移除退役表项。
/// 此函数不授权跨平面/自交/流形资格，不能用它跳过原Arrangement/TX证书与最终源验证。
pub fn assemble_planar_brep_regions_in_place(
    topology: &mut BRepTopology,
    surface: &SurfaceGeometry,
    orientation: FaceOrientation,
    previous_faces: &[FaceId],
    regions: &[PlanarBRepRegion],
    max_entries: usize,
) -> Result<PlanarBRepRegionAssembly, PlanarBRepRegionError> {
    let SurfaceGeometry::Plane(plane) = surface else {
        return Err(PlanarBRepRegionError::InvalidTopology);
    };
    // 旧同框入口仍保持严格原资格；只有新显式Frame请求允许同几何异参数架。
    for id in previous_faces {
        let face = topology
            .faces
            .get(id.0)
            .ok_or(PlanarBRepRegionError::InvalidTopology)?;
        if !matches!(face.surface, SurfaceGeometry::Plane(p) if p == *plane)
            || face.orientation != orientation
        {
            return Err(PlanarBRepRegionError::InvalidTopology);
        }
    }
    let frames = core::iter::repeat_n(
        PlanarBRepRegionFrame {
            plane: *plane,
            orientation,
        },
        regions.len(),
    );
    append(topology, previous_faces, regions, frames, max_entries, None)
}

/// 以每个Region获证的原生框装配同一几何平面组；旧native pcurve/Loop复用仍严格逐值。
/// 原长度预算认证每条Line的完整trim，全部规划及输出预算通过后才追加。
pub fn assemble_planar_brep_regions_with_frames_in_place(
    topology: &mut BRepTopology,
    previous_faces: &[FaceId],
    regions: &[PlanarBRepRegion],
    frames: &[PlanarBRepRegionFrame],
    max_entries: usize,
    tolerance: f32,
) -> Result<PlanarBRepRegionAssembly, PlanarBRepRegionError> {
    let plan = plan::with_frames(
        topology,
        previous_faces,
        regions,
        frames,
        max_entries,
        tolerance,
    )?;
    Ok(append_plan(topology, plan))
}

fn append(
    topology: &mut BRepTopology,
    previous: &[FaceId],
    regions: &[PlanarBRepRegion],
    frames: impl Clone + ExactSizeIterator<Item = PlanarBRepRegionFrame>,
    max: usize,
    tolerance: Option<f32>,
) -> Result<PlanarBRepRegionAssembly, PlanarBRepRegionError> {
    let plan = prepare::build(topology, previous, regions, frames, max, tolerance)?;
    Ok(append_plan(topology, plan))
}
fn append_plan(topology: &mut BRepTopology, plan: prepare::Plan) -> PlanarBRepRegionAssembly {
    topology.loops.extend(plan.loops);
    topology.faces.extend(plan.faces);
    topology.pcurves.extend(plan.pcurves);
    plan.report
}
