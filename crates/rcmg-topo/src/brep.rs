//! 渲染网格和离散算法使用的派生多面体拓扑。
//!
//! 精确建模主数据使用 crate 根导出的 `BRepTopology`；本类型不保存解析曲线和曲面。

mod ring;
pub(crate) use ring::ring_uses;
pub(crate) mod incidence;

extern crate alloc;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 顶点索引
pub type VertexIndex = usize;
/// 边索引
pub type EdgeIndex = usize;
/// 面索引
pub type FaceIndex = usize;

/// 拓扑顶点
#[derive(Debug, Clone)]
pub struct Vertex {
    /// 几何位置，整份模型保持同一长度单位L；Xor适配使用m。
    pub position: XYZ<f32>,
    /// 关联的全部无向边；构造/编辑接口维护，直接改公开表后须重建邻接
    pub edges: Vec<EdgeIndex>,
}

impl Vertex {
    /// 创建新顶点
    pub fn new(position: XYZ<f32>) -> Self {
        Self {
            position,
            edges: Vec::new(),
        }
    }
}

/// 拓扑边
#[derive(Debug, Clone)]
pub struct Edge {
    /// 起点
    pub start: VertexIndex,
    /// 终点
    pub end: VertexIndex,
    /// 派生无向拓扑的第一侧面槽；不表示世界坐标左侧
    pub left_face: Option<FaceIndex>,
    /// 派生无向拓扑的第二侧面槽；精确有向Face另用BRepTopology
    pub right_face: Option<FaceIndex>,
}

impl Edge {
    /// 创建新边
    pub fn new(start: VertexIndex, end: VertexIndex) -> Self {
        Self {
            start,
            end,
            left_face: None,
            right_face: None,
        }
    }

    /// 判断是否为边界边
    pub fn is_boundary(&self) -> bool {
        self.left_face.is_none() || self.right_face.is_none()
    }
}

/// 拓扑面
#[derive(Debug, Clone)]
pub struct Face {
    /// 边界边（外环）
    pub outer_loop: Vec<EdgeIndex>,
    /// 内环（孔）
    pub inner_loops: Vec<Vec<EdgeIndex>>,
}

impl Face {
    /// 创建新面
    pub fn new(outer_loop: Vec<EdgeIndex>) -> Self {
        Self {
            outer_loop,
            inner_loops: Vec::new(),
        }
    }

    /// 添加内环
    pub fn add_hole(&mut self, hole: Vec<EdgeIndex>) {
        self.inner_loops.push(hole);
    }

    /// 获取所有边
    pub fn all_edges(&self) -> Vec<EdgeIndex> {
        let mut edges = self.outer_loop.clone();
        for hole in &self.inner_loops {
            edges.extend(hole);
        }
        edges
    }
}

/// 派生直边多面体；表下标在压实后会变化，编辑回执提供旧新映射。
/// 公开表直接改写后，应通过`rebuild_incidence`恢复缓存；不是精确作者身份。
#[derive(Debug, Clone)]
pub struct BRep {
    /// 顶点列表
    pub vertices: Vec<Vertex>,
    /// 边列表
    pub edges: Vec<Edge>,
    /// 面列表
    pub faces: Vec<Face>,
}

impl BRep {
    /// 创建空的 B-Rep
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            edges: Vec::new(),
            faces: Vec::new(),
        }
    }

    /// 添加顶点
    pub fn add_vertex(&mut self, position: XYZ<f32>) -> VertexIndex {
        let index = self.vertices.len();
        self.vertices.push(Vertex::new(position));
        index
    }

    /// 添加边
    pub fn add_edge(&mut self, start: VertexIndex, end: VertexIndex) -> EdgeIndex {
        let index = self.edges.len();
        self.edges.push(Edge::new(start, end));

        // 更新顶点的边列表
        if start < self.vertices.len() {
            self.vertices[start].edges.push(index);
        }

        if end != start && end < self.vertices.len() {
            self.vertices[end].edges.push(index);
        }
        index
    }

    /// 添加面
    pub fn add_face(&mut self, edges: Vec<EdgeIndex>) -> FaceIndex {
        let index = self.faces.len();
        for &at in &edges {
            if let Some(edge) = self.edges.get_mut(at) {
                if edge.left_face.is_none() {
                    edge.left_face = Some(index);
                } else if edge.right_face.is_none() {
                    edge.right_face = Some(index);
                }
            }
        }
        self.faces.push(Face::new(edges));
        index
    }

    /// 计算有限环图的Euler特征：V-E+Σ(1-孔数)，未验证的表不因此获得拓扑证书。
    pub fn euler_characteristic(&self) -> i128 {
        self.vertices.len() as i128 - self.edges.len() as i128
            + self
                .faces
                .iter()
                .map(|f| 1 - f.inner_loops.len() as i128)
                .sum::<i128>()
    }

    /// 获取顶点的度数
    pub fn vertex_degree(&self, vertex: VertexIndex) -> usize {
        if vertex < self.vertices.len() {
            self.vertices[vertex].edges.len()
        } else {
            0
        }
    }

    /// 获取边界边
    pub fn boundary_edges(&self) -> Vec<EdgeIndex> {
        self.edges
            .iter()
            .enumerate()
            .filter(|(_, e)| e.is_boundary())
            .map(|(i, _)| i)
            .collect()
    }

    /// 获取面的顶点
    pub fn face_vertices(&self, face: FaceIndex) -> Vec<VertexIndex> {
        if face >= self.faces.len() {
            return Vec::new();
        }

        ring_uses(self, &self.faces[face].outer_loop)
            .map(|ring| {
                ring.into_iter()
                    .map(|(e, forward)| {
                        if forward {
                            self.edges[e].start
                        } else {
                            self.edges[e].end
                        }
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 按原有序无向边推断闭环顶点，孔/外环共用；错误不返回空成功。
    /// 输入必须是本模型的边身份，不按坐标焊接，不认证几何自交或孔包含。
    pub fn boundary_vertices(
        &self,
        edges: &[EdgeIndex],
    ) -> Result<Vec<VertexIndex>, crate::BRepOperationError> {
        ring_uses(self, edges)
            .map(|uses| {
                uses.into_iter()
                    .map(|(id, forward)| {
                        if forward {
                            self.edges[id].start
                        } else {
                            self.edges[id].end
                        }
                    })
                    .collect()
            })
            .map_err(|_| crate::BRepOperationError::InvalidBoundary)
    }

    /// 验证有限位置、引用、简单外环/孔环及每边不超过两面use；不认证几何孔包含/顶点流形扇。
    pub fn validate(&self) -> bool {
        crate::euler_ops::incidence::Incidence::build(self, usize::MAX).is_ok()
    }
}

impl Default for BRep {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
