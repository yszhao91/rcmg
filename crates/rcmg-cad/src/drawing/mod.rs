//! 与 UI 无关的工程图领域算法。

mod break_view;
mod breakout;
mod measurement;
mod projection;
mod projection_clip;
mod clip;
mod section;
mod types;

pub use break_view::{DrawingBreakError, compress_broken_view};
pub use breakout::{DrawingBreakoutError, compose_breakout_view};
pub use measurement::{
    DrawingAngularSweep, DrawingMeasurementError, DrawingOrdinateAxis,
    measure_projected_angle, measure_projected_distance, measure_projected_ordinate,
    measure_projected_radius,
};
pub use projection::{
    DrawingProjectionFrame, project_orthographic_half_space_view, project_orthographic_point,
    project_orthographic_view,
};
pub use clip::clip_projected_view_to_circle;
pub use section::{DrawingSectionError, DrawingSectionOptions, project_exact_section_view};
pub use types::{
    DrawingLineKind, DrawingLineSource, DrawingLineVisibility, DrawingProjectedEdge,
    DrawingProjectedView, DrawingProjectionError, DrawingProjectionHalfSpace,
    DrawingProjectionOptions, DrawingStandard, DrawingViewBounds,
};
