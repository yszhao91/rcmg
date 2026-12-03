//! 工程分析、检查与工程图。

/// 面积、体积、质心、惯性与曲线长度。
pub mod measurement {
    pub use crate::exact_curve_length::*;
    pub use crate::exact_face_area::*;
    pub use crate::exact_mass_properties::*;
    pub use crate::measurement::*;
}

/// 工程图、投影、剖视与标注。
pub mod drawing {
    pub use crate::drawing::*;
}

/// B-Rep 完整性与几何诊断。
pub mod diagnostics {
    pub use crate::exact_brep_diagnostics::*;
    pub use crate::exact_face_probe::*;
    pub use crate::exact_shell_classifier::*;
    pub use crate::exact_shell_nesting::*;
    pub use crate::exact_solid_audit::*;
}
