//! 参数曲面的局部精化与有限交线追踪；全局分支枚举由调用者负责。
mod adapters;
mod branch;
mod discovery;
mod discovery_types;
mod function_surface;
mod numeric;
mod nurbs_adapter;
mod refine;
mod sampling;
mod search;
mod trace;
mod trace_numeric;
mod types;

pub use branch::trace_surface_branch;
pub use discovery::discover_surface_intersections;
pub use discovery_types::{
    SurfaceBranch, SurfaceSearchOptions, SurfaceSearchReport, SurfaceSearchTermination,
};
pub use function_surface::FunctionSurface;
pub use nurbs_adapter::NurbsIntersectionSurface;
pub use refine::{refine_curve_surface_intersection, refine_ray_surface_intersection};
pub use search::{curve_surface_intersection, ray_surface_intersection};
pub use trace::{surface_surface_intersection, trace_surface_intersection};
pub use types::{
    CurveSurfaceIntersection, IntersectionError, Surface, SurfaceIntersectionSeed,
    SurfaceSurfaceIntersection, SurfaceTraceReport, SurfaceTraceTermination,
};

#[cfg(test)]
mod tests;
