//! RCMG 唯一权威的精确 B-Rep 拓扑与解析几何支撑
//!
//! 精确拓扑是建模主数据；三角网格和多面体拓扑只能作为可重建派生缓存。
//!
//! # 拓扑层次
//!
//! - **Solid**: 实体（最高层）
//! - **Shell**: 壳体（封闭或开放）
//! - **Face**: 面（带方向的曲面）
//! - **Loop**: 环（外环或内环）
//! - **Edge**: 边（带方向的曲线）
//! - **Vertex**: 顶点（点）
//!
//! # 示例
//!
//! 以下代码是精确 B-Rep 数据组织的概念示例：
//!
//! ```text
//! use rcmg_cad::brep::{BRepSolid, BRepShell, BRepFace};
//!
//! let mut solid = BRepSolid::new();
//! let shell = BRepShell::new(true); // 封闭壳体
//! solid.add_shell(shell);
//! ```

/// 基础拓扑健康摘要、曲线和曲面表示分类。
pub mod diagnostics;

mod edge_uses;
mod elements;
mod geometry;
mod ids;
mod pcurve;
mod periodic_seams;
mod planar_partitions;
mod topology;
mod validation;

pub use elements::{
    BRepEdge, BRepFace, BRepLoop, BRepShell, BRepSolid, BRepVertex, EdgeOrientation,
    FaceOrientation, OrientedEdge,
};
pub use geometry::{
    CurveGeometry, LoftContinuity, LoftEndCondition, SurfaceGeometry, SweepFrame, SweepLaw,
};
pub use ids::{EdgeId, FaceId, LoopId, ShellId, VertexId};
pub use pcurve::{BRepPCurve, ParametricCurve2D};
pub use topology::{BRepStatistics, BRepTopology};

#[cfg(test)]
mod tests;
