//! 原通用图节点、位置与邻接存储；未校验修改入口保持原合同。
use crate::XYZ as Vec3;
use alloc::{vec, vec::Vec};
#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// 图节点
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize), serde(transparent))]
pub struct NodeId(#[doc = "原图稠密节点序号。"] pub usize);

/// 图边
#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(
    feature = "serde",
    derive(Serialize, Deserialize),
    serde(deny_unknown_fields)
)]
pub struct Edge {
    /// 起点节点。
    pub from: NodeId,
    /// 终点节点。
    pub to: NodeId,
    /// 该图统一代价单位的边权重。
    pub cost: f32,
}

/// 图结构
#[derive(Debug, Clone)]
pub struct Graph {
    /// 节点位置的同单位XYZ嵌入；非空间图可保持原零坐标。
    pub nodes: Vec<Vec3>,
    /// 以原节点序号关联的邻接表。
    pub edges: Vec<Vec<(NodeId, f32)>>, // 邻接表：(目标节点, 代价)
}

impl Graph {
    /// 创建新图
    pub fn new(num_nodes: usize) -> Self {
        Self {
            nodes: vec![Vec3::ZERO; num_nodes],
            edges: vec![Vec::new(); num_nodes],
        }
    }

    /// 添加边
    pub fn add_edge(&mut self, from: NodeId, to: NodeId, cost: f32) {
        self.edges[from.0].push((to, cost));
    }

    /// 添加双向边
    pub fn add_bidirectional_edge(&mut self, a: NodeId, b: NodeId, cost: f32) {
        self.add_edge(a, b, cost);
        self.add_edge(b, a, cost);
    }

    /// 获取邻居
    pub fn neighbors(&self, node: NodeId) -> &[(NodeId, f32)] {
        &self.edges[node.0]
    }
}
