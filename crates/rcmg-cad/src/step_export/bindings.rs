//! 调用方稳定拓扑名称到 STEP 导出实体的类型化绑定。

use alloc::string::String;

/// B-Rep 中可作为 PMI shape aspect 目标的局部元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StepTopologyElement {
    #[doc = "按局部顶点表索引绑定一个顶点。"] Vertex(usize),
    #[doc = "按局部边表索引绑定一条边。"] Edge(usize),
    #[doc = "按局部面表索引绑定一个面。"] Face(usize),
    #[doc = "按局部实体表索引绑定一个实体。"] Solid(usize),
}

/// 一个稳定模型引用到局部 B-Rep 元素的显式绑定。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepPmiTargetBinding {
    #[doc = "PMI 目标引用的源对象稳定标识。"] pub source_id: String,
    #[doc = "跨重建保持稳定的拓扑持久名称。"] pub persistent_name: String,
    #[doc = "当前 B-Rep 中与持久名称对应的局部元素。"] pub element: StepTopologyElement,
}

/// 一次 STEP 拓扑写出产生的局部元素实体号目录。
pub(super) struct StepEntityCatalog {
    pub vertices: alloc::vec::Vec<i32>,
    pub edges: alloc::vec::Vec<i32>,
    pub faces: alloc::vec::Vec<Option<i32>>,
    pub solids: alloc::vec::Vec<i32>,
}

impl StepEntityCatalog {
    pub fn resolve(&self, element: StepTopologyElement) -> Option<i32> {
        match element {
            StepTopologyElement::Vertex(index) => self.vertices.get(index).copied(),
            StepTopologyElement::Edge(index) => self.edges.get(index).copied(),
            StepTopologyElement::Face(index) => self.faces.get(index).copied().flatten(),
            StepTopologyElement::Solid(index) => self.solids.get(index).copied(),
        }
    }
}
