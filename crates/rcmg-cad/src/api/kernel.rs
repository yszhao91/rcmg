//! 精确几何与拓扑内核。

/// B-Rep 数据结构、缝合、重建与诊断。
pub mod topology {
    pub use crate::brep::*;
    pub use crate::exact_brep_diagnostics::*;
    pub use crate::exact_brep_merge::*;
    pub use crate::exact_brep_sewing::*;
    pub use crate::exact_face_delete_heal::*;
    pub use crate::exact_fragment_rebuild::*;
    pub use crate::exact_sewing::*;
    pub use crate::exact_solid_audit::*;
}

/// 精确布尔与分类。
pub mod boolean {
    pub use crate::exact_analytic_boolean_pipeline::*;
    pub use crate::exact_boolean::*;
    pub use crate::exact_boolean_classification::*;
    pub use crate::exact_boolean_sequence::*;
    pub use crate::exact_brep_boolean::*;
    pub use crate::exact_convex_boolean::*;
    pub use crate::exact_convex_split::*;
}

/// 曲线、曲面与 B-Rep 相交。
pub mod intersection {
    pub use crate::exact_conic_intersection::*;
    pub use crate::exact_intersection::*;
    pub use crate::exact_intersection_builder::*;
    pub use crate::exact_intersection_graph::*;
    pub use crate::exact_quadric_intersection::*;
    pub use crate::exact_surface_intersection_trace::*;
}

/// 曲面求值、微分、裁剪、延伸与反求。
pub mod surface {
    pub use crate::exact_planar_pcurve::{PlanarCoordinates, PlanarPCurveError};
    pub use crate::exact_surface_differential::*;
    pub use crate::exact_surface_extend::*;
    pub use crate::exact_surface_inverse::*;
    pub use crate::exact_surface_offset::*;
    pub use crate::exact_surface_parameter::*;
    pub use crate::exact_surface_selective_untrim::*;
    pub use crate::exact_surface_trim::*;
}

/// 解析几何识别与特征识别。
pub mod recognition {
    pub use crate::exact_analytic_recognition::*;
    pub use crate::exact_cylindrical_recognition::*;
    pub use crate::exact_hole_recognition::*;
}

/// 稳定子形引用与特征协议。
pub mod reference {
    pub use crate::exact_face_fragment_lineage::*;
    pub use crate::exact_feature_protocol::*;
    pub use crate::exact_subshape_reference::*;
    pub use crate::exact_topology_document::*;
    pub use crate::exact_topology_naming::*;
}
