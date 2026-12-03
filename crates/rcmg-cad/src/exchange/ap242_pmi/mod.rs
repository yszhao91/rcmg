//! ISO 10303-242 PMI 交换中间模型。
//!
//! PMI 语义、形状关联和呈现保持分离，STEP writer 只负责确定性编码。

mod model;
mod validation;

pub use model::{
    Ap242ApplicationProtocol, Ap242LeaderLine, Ap242LeaderLineKind, Ap242LeaderPoint,
    Ap242LeaderPointSymbol, Ap242PmiDiagnostic, Ap242PmiDiagnosticCode, Ap242PmiItem,
    Ap242PmiMode, Ap242PmiPackage, Ap242PmiPresentation, Ap242PmiValidation, Ap242SavedView,
    Ap242SavedViewCamera, Ap242ShapeAspectReference, Ap242ShapeAspectRole, Ap242ViewProjection,
};
