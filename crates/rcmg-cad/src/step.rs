//! STEP 文件解析与写出（ISO 10303 Part 21）。

#![allow(missing_docs)]

extern crate alloc;

mod access;
mod basic_entities;
mod geometry;
mod model;
mod parser;
mod spline_entities;
mod surface_entities;
mod syntax;
mod topology_entities;
mod units;
mod writer;

pub use crate::step_brep::{StepBrepImport, StepBrepProvenance};
pub use model::{StepEntity, StepFile};

#[cfg(test)]
mod tests;
