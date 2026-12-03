//! # rcmg-bim
//!
//! 建筑构件、工程量和空间关系；IFC I/O 仅为有限元数据格式，不导入完整 IFC 几何。

#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

pub mod ifc;
pub mod ifc_io;
pub mod quantity;
pub mod spatial;

pub use ifc::*;
pub use ifc_io::*;
pub use quantity::*;
pub use spatial::*;
