//! CAD 建模领域适配层。
//!
//! 本 crate 负责精确几何内核、参数化特征、装配、制造与交换格式的领域组合。新增代码
//! 应优先使用 [`api`] 中的专业子域入口；根级模块路径仅承担兼容和 crate 内部装配。

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]

extern crate alloc;

include!("registry_core.rs");
include!("registry_exact.rs");
include!("registry_sheet_metal.rs");
include!("registry_exchange.rs");

/// 专业 CAD 能力的唯一分域公共门面。
pub mod api;
mod direct_body_source;
mod exact_exchange_surface;
mod exact_revolved_line_canonicalization;
pub mod standard_parts;
pub mod structure_catalog;

mod gearing;
mod pmi;
mod public_exports;
pub use public_exports::*;
