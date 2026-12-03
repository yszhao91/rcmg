//! 直接建模权威源；v1/v2保Line/Plane，显式v3受限解析支撑，不保存渲染三角或特征图。

mod analytic;
mod canonical;
mod circle;
mod create;
mod decode;
mod encode;
mod entry_count;
mod erase;
mod errors;
mod evolution;
mod extrude;
mod identity;
mod imprint;
mod index;
mod line;
mod native_parameters;
mod open_pull;
mod planar_labels;
mod planar_lines;
mod profile;
mod pull;
mod roots;
mod surface_scope;
mod surface_work;
mod types;
mod validate;

pub use circle::create_planar_circle;
pub use create::create_planar_face;
pub use erase::{
    DirectBodyElementEraseBudget, DirectBodyEraseBudget, DirectBodyEraseChange,
    DirectBodyEraseError, direct_body_erase_source_element_count, erase_body_edges,
    erase_body_elements,
};
pub use errors::DirectBodySourceError;
pub use extrude::extrude_open_face;
pub use imprint::{imprint_planar_face, imprint_solid_face};
pub use line::{
    DirectBodyLineBudget, DirectBodyLineChange, DirectBodyLineEditResult, DirectBodyLineError,
    DirectBodyPlanarLineEdge, DirectBodyPlanarLineScope, DirectBodyPlanarLineVertex,
    DirectBodyRootLineRequest, DirectBodySpatialLineParameter, DirectBodySpatialLineRequest,
    insert_planar_face_line, insert_planar_root_line, insert_spatial_line,
};
pub use native_parameters::native_parameter_entry_count;
pub use open_pull::{certify_open_shell_face_pull, pull_open_shell_face};
pub use pull::pull_solid_face;
pub use surface_scope::{DirectBodySurfaceEditScope, DirectBodySurfaceTarget};
pub use surface_work::pull_direct_body_face;
pub use types::*;

#[cfg(test)]
mod tests;
