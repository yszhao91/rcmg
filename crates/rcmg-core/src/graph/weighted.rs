//! 不可变的已校验图合同与搜索结果；只保存原Graph，不建第二份邻接。
mod model;
mod search;
pub use model::{GraphError, GraphLimits, WeightedGraph};
pub use search::{GraphSearch, ShortestPath, distances, shortest_path};
#[cfg(test)]
mod tests;
