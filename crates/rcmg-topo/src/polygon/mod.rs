//! 直边平面材料域：原生f64布尔与正规化；不持有CAD作者或历史。
mod arc;
mod atoms;
mod boundary;
mod classify;
mod clip;
mod clip_types;
#[cfg(all(test, feature = "std"))]
mod diagnostics;
mod index;
mod offset;
mod offset_types;
mod overlay;
mod projection;
mod selection;
mod split;
mod types;
pub use offset::{offset_polygons, offset_polygons_with, stroke_polylines, stroke_polylines_with};
pub use offset_types::{PolygonOffsetResult, PolygonStrokePiece};
pub use overlay::{normalize_polygons, polygon_boolean, polygon_boolean_with};
pub use projection::{project_polygon_contours, restore_polygon_boundaries};
pub use types::*;
pub use clip::clip_halfplanes_to_box;
pub use clip_types::{HalfPlaneClip, HalfPlaneClipError, HalfPlaneClipOptions, ClipConstraint};
