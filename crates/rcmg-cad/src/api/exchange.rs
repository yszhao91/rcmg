//! CAD 文件交换与持久化。

pub use crate::exchange::*;

/// STEP 交换。
pub mod step {
    pub use crate::step::*;
    pub use crate::step_export::*;
}

/// IGES 交换。
pub mod iges {
    pub use crate::iges::*;
    pub use crate::iges_export::*;
}

/// 三角网格交换。
pub mod mesh {
    pub use crate::mesh_exchange::*;
    pub use crate::obj::*;
    pub use crate::stl::*;
}

/// Xor 原生文档持久化。
pub mod native {
    pub use crate::serialization::*;
}
