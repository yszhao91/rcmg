//! 直边平面材料域：原生f64布尔与正规化；不持有CAD作者或历史。
mod arc;
mod atoms;
mod boundary;
mod classify;
#[cfg(all(test, feature = "std"))]
mod diagnostics;
mod index;
mod overlay;
mod projection;
mod selection;
mod split;
mod types;
pub use overlay::{normalize_polygons, polygon_boolean, polygon_boolean_with};
pub use projection::{project_polygon_contours, restore_polygon_boundaries};
pub use types::*;
