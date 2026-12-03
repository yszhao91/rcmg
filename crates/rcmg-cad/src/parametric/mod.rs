//! 参数化建模核心
//!
//! 提供特征树（Feature Tree）、参数系统（Parameter System）和依赖图（Dependency Graph）。

pub mod document;
pub mod expression;
pub mod feature;
pub mod parameter;
pub mod tree;

pub use document::{Document, DocumentId};
pub use expression::{Expression, ExpressionError};
pub use feature::{
    Feature, FeatureContext, FeatureError, FeatureId, FeatureNode, FeatureResult, FeatureState,
};
pub use parameter::{Parameter, ParameterId, ParameterTable, ParameterValue};
pub use tree::{DependencyGraph, FeatureTree};
