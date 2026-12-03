//! 原exact Plane分组元数据；只定位潜在重分割面，不代表覆盖/碰撞已经通过。
use super::*;

pub(super) struct Batch {
    pub plane: PlaneSurface<f32>,
    pub old: Vec<FaceId>,
    pub swept: Vec<FaceId>,
}
/// 字段私有，只能由本次原工具和来源的exact Plane关系构造，不能外传任意skip集合。
pub(in crate::direct_body_source::open_pull) struct FaceGroups {
    batches: Vec<Batch>,
    candidates: BTreeSet<FaceId>,
}
impl FaceGroups {
    pub(in crate::direct_body_source::open_pull) fn contains(&self, face: FaceId) -> bool {
        self.candidates.contains(&face)
    }
    pub(super) fn into_batches(self) -> Vec<Batch> {
        self.batches
    }
}
pub(super) fn build(
    topology: &BRepTopology,
    extruded: &crate::ExactExtrudeResult,
    selected: FaceId,
) -> Result<FaceGroups, Error> {
    let mut batches: Vec<Batch> = Vec::new();
    for edge in &extruded.edges {
        let SurfaceGeometry::Plane(plane) = extruded.topology.faces[edge.side_face.0].surface
        else {
            return Err(Error::OpenShellPullUnsupported("生成侧壁不是已获证Plane"));
        };
        let mut found = None;
        for (at, other) in batches.iter().enumerate() {
            if project::same_plane(other.plane, plane)?.is_some() {
                found = Some(at);
                break;
            }
        }
        if let Some(at) = found {
            batches[at].swept.push(edge.side_face);
        } else {
            batches.push(Batch {
                plane,
                old: Vec::new(),
                swept: vec![edge.side_face],
            });
        }
    }
    let mut candidates = BTreeSet::new();
    for batch in &mut batches {
        for face in &topology.faces {
            if face.id == selected {
                continue;
            }
            let SurfaceGeometry::Plane(other) = face.surface else {
                return Err(Error::UnsupportedGeometry("重分割只接Plane"));
            };
            if project::same_plane(batch.plane, other)?.is_some() {
                batch.old.push(face.id);
                candidates.insert(face.id);
            }
        }
    }
    Ok(FaceGroups {
        batches,
        candidates,
    })
}
