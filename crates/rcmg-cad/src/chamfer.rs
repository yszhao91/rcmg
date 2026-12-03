//! 三维倒角轮廓构造。
//!
//! 参数解析、局部几何框架、单角点构造、选择集解析和闭合面处理相互独立。精确 B-Rep
//! 倒角由精确特征内核承担，本模块提供可诊断的离散轮廓能力。

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

mod face;
mod frame;
mod model;
mod profile;
mod selection;

pub use face::face_chamfer;
pub use model::{ChamferMode, ChamferParams};
pub use profile::chamfer_edge;
pub use selection::{ChamferCorner, ChamferedCorner, chamfer_corners, chamfer_edges};

#[cfg(test)]
#[path = "chamfer/tests.rs"]
mod tests;
