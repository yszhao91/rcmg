//! 二维草图与制图交换格式的统一门面。

mod dxf;
mod model;

#[cfg(feature = "std")]
pub use dxf::normalize_dxf_source;
pub use dxf::{DxfError, DxfReadOptions, DxfWriteOptions, read_dxf, write_dxf};
pub use model::{
    PlanarBlockDefinition, PlanarDimension, PlanarDimensionAssociation, PlanarDimensionKind,
    PlanarDimensionPoint, PlanarDimensionPointRole, PlanarEntityGeometry, PlanarExchangeDiagnostic,
    PlanarExchangeDocument, PlanarExchangeEntity, PlanarExchangeSeverity, PlanarHatch,
    PlanarHatchEdge, PlanarHatchFill, PlanarHatchLoop, PlanarMText, PlanarMTextAttachment,
    PlanarMTextDirection, PlanarMTextLineSpacing, PlanarMTextLineSpacingStyle,
    PlanarMTextOrientation, PlanarPolylineVertex, PlanarText, PlanarTextHorizontalAlignment,
    PlanarTextVerticalAlignment,
};
