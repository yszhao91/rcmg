//! 可制造性、钣金与框架能力。

/// 钣金设计、折弯、法兰、释放槽与展开。
pub mod sheet_metal {
    pub use crate::sheet_metal::*;
    pub use crate::sheet_metal_bend::*;
    pub use crate::sheet_metal_corner_closure::*;
    pub use crate::sheet_metal_edge_flange::*;
    pub use crate::sheet_metal_manufacturing::*;
    pub use crate::sheet_metal_multi_edge_flat_pattern::*;
    pub use crate::sheet_metal_relief::*;
    pub use crate::sheet_metal_unfold::*;
}

/// 框架端部、接头、斜接与制造数据。
pub mod frame {
    pub use crate::exact_frame_end_trim::*;
    pub use crate::exact_frame_joint::*;
    pub use crate::exact_frame_line_prepare::*;
    pub use crate::exact_frame_manufacturing::*;
    pub use crate::exact_frame_miter::*;
}
