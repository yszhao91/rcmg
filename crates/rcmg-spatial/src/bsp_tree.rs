//! f32三角源到唯一通用f64平面BSP的适配；建树失败不能丢成空树。
use crate::{PlaneBspBuildError, PlaneBspNode, PlaneBspOptions, PlaneBspTree};
use alloc::{boxed::Box, vec::Vec};

mod plane;
mod primitive;
pub use plane::{BspPlane, PointClassification};
pub use primitive::{Triangle, TriangleClassification};

/// 三角BSP节点；派生平面使用f64，源顶点仍使用原f32身份。
#[derive(Debug, Clone)]
pub struct BSPNode {
    pub plane: BspPlane,
    pub coplanar: Vec<Triangle>,
    pub front: Option<Box<BSPNode>>,
    pub back: Option<Box<BSPNode>>,
}

impl BSPNode {
    /// 在原统一BSP预算内建树；仅空输入产生`Ok(None)`。
    pub fn build(
        triangles: Vec<Triangle>,
        tolerance: f32,
    ) -> Result<Option<Self>, PlaneBspBuildError> {
        let tree = PlaneBspTree::try_build(
            triangles,
            PlaneBspOptions {
                tolerance: f64::from(tolerance),
                ..Default::default()
            },
        )?;
        tree.root.map(|node| convert_node(*node)).transpose()
    }

    pub fn collect_triangles(&self) -> Vec<Triangle> {
        let mut result = Vec::new();
        collect_node(self, &mut result);
        result
    }
}

/// 三角BSP公开入口，内部始终复用同一个通用平面树。
#[derive(Debug, Clone)]
pub struct BSPTree {
    pub root: Option<BSPNode>,
    pub tolerance: f32,
}

impl BSPTree {
    pub fn from_triangles(
        triangles: Vec<Triangle>,
        tolerance: f32,
    ) -> Result<Self, PlaneBspBuildError> {
        Ok(Self {
            root: BSPNode::build(triangles, tolerance)?,
            tolerance,
        })
    }

    pub fn collect_triangles(&self) -> Vec<Triangle> {
        self.root
            .as_ref()
            .map_or_else(Vec::new, BSPNode::collect_triangles)
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }
}

fn convert_node(node: PlaneBspNode<Triangle, f64>) -> Result<BSPNode, PlaneBspBuildError> {
    Ok(BSPNode {
        plane: BspPlane::from_geometry_plane(node.plane)?,
        coplanar: node.coplanar,
        front: node
            .front
            .map(|child| convert_node(*child).map(Box::new))
            .transpose()?,
        back: node
            .back
            .map(|child| convert_node(*child).map(Box::new))
            .transpose()?,
    })
}

fn collect_node(node: &BSPNode, result: &mut Vec<Triangle>) {
    if let Some(front) = &node.front {
        collect_node(front, result);
    }
    result.extend_from_slice(&node.coplanar);
    if let Some(back) = &node.back {
        collect_node(back, result);
    }
}
