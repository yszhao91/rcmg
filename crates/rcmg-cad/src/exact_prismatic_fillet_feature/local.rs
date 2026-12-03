//! 局部圆角装配与中性邻接数据；算法分别归常半径、边界、边重连和端截线叶。
mod boundary;
mod constant;
mod edges;
mod end_arc;
mod pcurve;
extern crate alloc;

use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_surface::CylindricalSurface;
use rcmg_topo::{
    BRepTopology, CurveGeometry, EdgeId, EdgeOrientation, FaceId, FaceOrientation, OrientedEdge,
    SurfaceGeometry, VertexId,
};

use crate::{
    ExactFeatureError, ExactFeatureKernelResult, ExactIntersectionCurve3, ExactResolvedSubshape,
    ExactSubshapeEvolution, ExactSubshapeReference, PlaneCylinderIntersection,
    exact_intersection_curve_brep::brep_curve, intersect_plane_cylinder,
};

use super::{
    FilletGeometry, adjacent_faces, conic_range, exact_face_plane, face_contains_vertex,
    face_loops, kernel, kernel_display, refresh_pcurves,
};
pub(super) use pcurve::populate_blend_pcurves;

pub(super) use boundary::{end_neighborhood, opposite_face_orientation};
pub(super) use constant::execute_constant_fillet;
pub(super) use edges::{
    add_line, insert_end_arc, replace_face_edge, retarget_line_edge, rewrite_line,
};
pub(super) use end_arc::add_end_arc;
#[derive(Debug, Clone, Copy)]
pub(super) struct EndNeighborhood {
    pub(super) face: FaceId,
    pub(super) boundary_edges: [EdgeId; 2],
}

pub(super) struct LocalFilletChange {
    pub(super) affected_faces: Vec<FaceId>,
    pub(super) generated: Vec<ExactSubshapeReference>,
}
