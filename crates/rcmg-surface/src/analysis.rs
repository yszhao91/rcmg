//! 曲面主曲率、质量评估与原点列参数化入口。
mod curvature;
mod frame;
mod parameterization;
mod quality;
mod types;

pub use curvature::SurfaceAnalysis;
pub use parameterization::{ParameterizationMethod, parameterize_points};
pub use quality::evaluate_surface_quality;
pub use types::{
    PrincipalDirectionStatus, SurfaceAnalysisError, SurfaceCurvature, SurfaceQuality, SurfaceType,
};

#[cfg(test)]
mod tests;
