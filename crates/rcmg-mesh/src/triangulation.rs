//! 唯一二维多边形内核的公开合同与私有模块装配。
mod boundary;
mod bridge;
mod bridge_numeric;
mod cdt;
mod control;
mod ear_clipping;
mod ear_wedge;
mod planar;
mod predicates;
mod spatial;
mod strict_convex;
#[cfg(test)]
mod tests;
mod types;

pub use boundary::{CertifiedF32Boundary, MetricBoundary, PolygonBoundaryPolicy};
pub use control::PolygonWorkError;
pub use planar::{
    triangulate_planar_polygon, triangulate_planar_polygon_with_boundary,
    triangulate_planar_polygon_with_work, triangulate_planar_polygon_with_work_and_boundary,
};
use predicates::{map_winding_error, orientation};
pub use spatial::{triangulate_polygon_3d_with_work, triangulate_simple_polygon_3d};
pub use types::{PlanarPolygonVertex, PolygonTriangulationError, PolygonTriangulationOptions};

mod provenance;
pub use provenance::{
    PolygonBoundarySide, PolygonBoundaryTriangle, triangulate_planar_polygon_with_provenance,
    triangulate_planar_polygon_with_provenance_and_work,
};
