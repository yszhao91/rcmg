//! # rcmg-bim
//!
//! BIM（建筑信息模型）支持库，提供 IFC 数据模型、空间关系管理、工程量计算等功能。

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
