//! 原Face方向与覆盖错误适配；数学/Owner仍由原核处理。
use super::super::*;
use crate::direct_body_source::planar_labels;
pub(super) fn senses(
    t: &BRepTopology,
    faces: &[FaceId],
    signs: &[bool],
    patch: Option<&patch::Orientation>,
) -> Result<BTreeMap<FaceId, coverage::Sense>, Error> {
    if faces.len() != signs.len() {
        return Err(Error::InvalidTopology("Face与工作Frame原环方向数量不符"));
    }
    faces
        .iter()
        .zip(signs)
        .map(|(&id, &ccw)| {
            let f = &t.faces[id.0];
            let sense = patch.map_or(f.orientation, |p| p.face(f.orientation));
            // signs已经是公共working UV环符号；Frame镜像已在其中，不能再乘一次same_plane。
            let positive = ccw ^ (sense == FaceOrientation::Reversed);
            Ok((
                id,
                if positive {
                    coverage::Sense::Positive
                } else {
                    coverage::Sense::Negative
                },
            ))
        })
        .collect()
}

pub(super) fn coverage_error(error: coverage::Error) -> Error {
    match error {
        coverage::Error::Budget => partition_error(LineError::Budget),
        coverage::Error::Owner(cause) => partition_error(planar_labels::owner_error(cause)),
        coverage::Error::MissingSense => Error::InvalidTopology("侧壁材料缺原Frame/sense证书"),
        coverage::Error::SameSenseOverlap => {
            Error::OpenShellPullUnsupported("同向侧壁正面积重叠未实现合并")
        }
        coverage::Error::BoundaryCount => Error::InvalidTopology("有向覆盖与同一净域数量不符"),
    }
}
