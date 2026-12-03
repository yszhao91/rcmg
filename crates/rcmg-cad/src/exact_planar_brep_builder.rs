//! 任意有向平面面片集合到闭合 B-Rep 实体的统一构造器。

extern crate alloc;

use alloc::{collections::BTreeMap, string::String, vec::Vec};
use core::fmt;
use rcmg_surface::PlaneSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceOrientation, OrientedEdge,
    SurfaceGeometry,
};

use crate::{ExactSewingError, ExactSewingFace, sew_exact_faces};

/// 平面面片闭合 B-Rep 构造结果。
#[derive(Debug, Clone)]
pub struct ExactPlanarBRepResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 结果面对应的来源名称集合。
    pub face_sources: Vec<Vec<String>>,
}

/// 平面面片 B-Rep 构造错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExactPlanarBRepError {
    /// 面缝合失败。
    Sewing(ExactSewingError),
    /// 输入包含退化面。
    DegenerateFace(usize),
    /// 参数曲线构造失败。
    PCurve,
    /// 生成的结果拓扑未通过校验。
    InvalidResult,
}

impl fmt::Display for ExactPlanarBRepError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sewing(error) => write!(formatter, "平面面片缝合失败: {error}"),
            Self::DegenerateFace(index) => write!(formatter, "平面面片 {index} 退化"),
            Self::PCurve => formatter.write_str("平面面片参数曲线构造失败"),
            Self::InvalidResult => formatter.write_str("平面面片结果拓扑不一致"),
        }
    }
}

/// 缝合有向平面面片并构造一个闭合实体。
pub fn brep_from_planar_faces(
    faces: &[ExactSewingFace],
    tolerance: f32,
) -> Result<ExactPlanarBRepResult, ExactPlanarBRepError> {
    let sewn = sew_exact_faces(faces, tolerance).map_err(ExactPlanarBRepError::Sewing)?;
    let mut topology = BRepTopology::new();
    let vertices = sewn
        .vertices
        .iter()
        .map(|point| topology.add_vertex(*point))
        .collect::<Vec<_>>();
    let mut edge_ids = BTreeMap::<(usize, usize), EdgeId>::new();
    let mut face_ids = Vec::with_capacity(sewn.faces.len());
    for (face_index, indices) in sewn.faces.iter().enumerate() {
        let loop_id = topology.add_loop(true);
        let mut occurrences = Vec::with_capacity(indices.len());
        for index in 0..indices.len() {
            let start = indices[index];
            let end = indices[(index + 1) % indices.len()];
            let key = if start < end {
                (start, end)
            } else {
                (end, start)
            };
            let edge_id = *edge_ids.entry(key).or_insert_with(|| {
                topology.add_edge(
                    vertices[key.0],
                    vertices[key.1],
                    CurveGeometry::Line {
                        start: sewn.vertices[key.0],
                        end: sewn.vertices[key.1],
                    },
                    (0.0, 1.0),
                )
            });
            occurrences.push(OrientedEdge {
                edge_id,
                orientation: if start < end {
                    EdgeOrientation::Forward
                } else {
                    EdgeOrientation::Reversed
                },
            });
        }
        topology.loops[loop_id.0].edges = occurrences;
        let boundary = &faces[face_index].boundary;
        let origin = boundary[0];
        let mut frame = None;
        for first in 1..boundary.len() {
            for second in first + 1..boundary.len() {
                let u = boundary[first] - origin;
                let v = boundary[second] - origin;
                if u.cross(v).length() > tolerance {
                    frame = Some((u.normalize(), u.cross(v).normalize()));
                    break;
                }
            }
            if frame.is_some() {
                break;
            }
        }
        let (u, normal) = frame.ok_or(ExactPlanarBRepError::DegenerateFace(face_index))?;
        let v = normal.cross(u);
        let face_id = topology.add_face(
            SurfaceGeometry::Plane(PlaneSurface::new(origin, u, v)),
            loop_id,
        );
        topology.faces[face_id.0].orientation = FaceOrientation::Forward;
        crate::populate_planar_face_pcurves(&mut topology, face_id, origin, u, v, tolerance)
            .map_err(|_| ExactPlanarBRepError::PCurve)?;
        face_ids.push(face_id);
    }
    let shell_id = topology.add_shell(true);
    topology.shells[shell_id.0].faces = face_ids;
    topology.add_solid(shell_id);
    if topology.validate().is_err() {
        return Err(ExactPlanarBRepError::InvalidResult);
    }
    Ok(ExactPlanarBRepResult {
        topology,
        face_sources: sewn.face_sources,
    })
}
