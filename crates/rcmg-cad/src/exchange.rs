//! 精确 CAD 交换格式的统一门面。

mod ap242_pmi;
mod detect;
mod exact_import;
mod metadata;
mod model;
mod planar;
mod provenance;

pub use ap242_pmi::{
    Ap242ApplicationProtocol, Ap242LeaderLine, Ap242LeaderLineKind, Ap242LeaderPoint,
    Ap242LeaderPointSymbol, Ap242PmiDiagnostic, Ap242PmiDiagnosticCode, Ap242PmiItem, Ap242PmiMode,
    Ap242PmiPackage, Ap242PmiPresentation, Ap242PmiValidation, Ap242SavedView,
    Ap242SavedViewCamera, Ap242ShapeAspectReference, Ap242ShapeAspectRole, Ap242ViewProjection,
};
pub use detect::detect_exact_format;
pub use exact_import::import_exact;
pub use model::{
    EmbeddedLengthUnit, ExactExchangeDiagnostic, ExactExchangeError, ExactExchangeFormat,
    ExactExchangeMetadata, ExactExchangeObjectMetadata, ExactExchangeProvenance,
    ExactExchangeSeverity, ExactExchangeStage, ExactImportOptions, ExactImportResult,
    ExactImportStats, ExactSourceRef, ExchangeFidelity, ExchangeRepresentationKind,
};
#[cfg(feature = "std")]
pub use planar::normalize_dxf_source;
pub use planar::{
    DxfError, DxfReadOptions, DxfWriteOptions, PlanarBlockDefinition, PlanarDimension,
    PlanarDimensionAssociation, PlanarDimensionKind, PlanarDimensionPoint,
    PlanarDimensionPointRole, PlanarEntityGeometry, PlanarExchangeDiagnostic,
    PlanarExchangeDocument, PlanarExchangeEntity, PlanarExchangeSeverity, PlanarHatch,
    PlanarHatchEdge, PlanarHatchFill, PlanarHatchLoop, PlanarMText, PlanarMTextAttachment,
    PlanarMTextDirection, PlanarMTextLineSpacing, PlanarMTextLineSpacingStyle,
    PlanarMTextOrientation, PlanarPolylineVertex, PlanarText, PlanarTextHorizontalAlignment,
    PlanarTextVerticalAlignment, read_dxf, write_dxf,
};
