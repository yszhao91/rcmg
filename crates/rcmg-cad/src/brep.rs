//! 精确 B-Rep 的 CAD 兼容入口。
//!
//! 权威实现位于 `rcmg_topo`；本模块仅保持既有 STEP/IGES 与 CAD API 路径兼容。

pub use rcmg_topo::{
    BRepEdge, BRepFace, BRepLoop, BRepShell, BRepSolid, BRepStatistics, BRepTopology,
    BRepVertex, CurveGeometry, EdgeId, EdgeOrientation, FaceId, FaceOrientation, LoopId,
    OrientedEdge, ShellId, SurfaceGeometry, VertexId,
};