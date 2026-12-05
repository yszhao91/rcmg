//! 通用图存储与搜索的唯一Owner；不依赖导航世界或产品对象。
mod model;
#[cfg(test)]
use crate::XYZ as Vec3;
pub use model::{Edge, Graph, NodeId};
pub mod astar;
pub mod dijkstra;
pub mod flow_field;
pub mod mst;

#[cfg(test)]
mod tests;

pub mod weighted;
pub use weighted::{
    GraphError, GraphLimits, GraphSearch, ShortestPath, WeightedGraph, distances, shortest_path,
};
