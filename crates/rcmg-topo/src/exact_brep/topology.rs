//! 原精确拓扑模型存储、访问与统计。

use super::{
    BRepEdge, BRepFace, BRepLoop, BRepPCurve, BRepShell, BRepSolid, BRepVertex, CurveGeometry,
    EdgeId, FaceId, LoopId, ShellId, SurfaceGeometry, VertexId,
};
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// B-Rep 拓扑模型。
///
/// 包含全部拓扑元素以及面边参数曲线关联。
#[derive(Debug, Clone)]
pub struct BRepTopology {
    /// 顶点列表
    pub vertices: Vec<BRepVertex>,
    /// 边列表
    pub edges: Vec<BRepEdge>,
    /// 环列表
    pub loops: Vec<BRepLoop>,
    /// 面列表
    pub faces: Vec<BRepFace>,
    /// 壳体列表
    pub shells: Vec<BRepShell>,
    /// 实体列表
    pub solids: Vec<BRepSolid>,
    /// 面边出现位置对应的二维参数曲线。
    pub pcurves: Vec<BRepPCurve>,
}

impl BRepTopology {
    /// 创建空的 B-Rep 拓扑
    pub fn new() -> Self {
        Self {
            vertices: Vec::new(),
            edges: Vec::new(),
            loops: Vec::new(),
            faces: Vec::new(),
            shells: Vec::new(),
            solids: Vec::new(),
            pcurves: Vec::new(),
        }
    }

    /// 添加一条面边参数曲线并返回关联索引。
    pub fn add_pcurve(&mut self, pcurve: BRepPCurve) -> usize {
        let index = self.pcurves.len();
        self.pcurves.push(pcurve);
        index
    }

    /// 查询指定面环边出现位置的参数曲线。
    pub fn pcurve(
        &self,
        face_id: FaceId,
        loop_id: LoopId,
        edge_index: usize,
    ) -> Option<&BRepPCurve> {
        self.pcurves.iter().find(|pcurve| {
            pcurve.face_id == face_id
                && pcurve.loop_id == loop_id
                && pcurve.edge_index == edge_index
        })
    }

    /// 添加顶点
    pub fn add_vertex(&mut self, point: XYZ<f32>) -> VertexId {
        let id = VertexId(self.vertices.len());
        self.vertices.push(BRepVertex::new(id, point));
        id
    }

    /// 添加边
    pub fn add_edge(
        &mut self,
        start_vertex: VertexId,
        end_vertex: VertexId,
        curve: CurveGeometry,
        parameter_range: (f32, f32),
    ) -> EdgeId {
        let id = EdgeId(self.edges.len());
        self.edges.push(BRepEdge::new(
            id,
            start_vertex,
            end_vertex,
            curve,
            parameter_range,
        ));
        id
    }

    /// 添加环
    pub fn add_loop(&mut self, is_outer: bool) -> LoopId {
        let id = LoopId(self.loops.len());
        self.loops.push(BRepLoop::new(id, is_outer));
        id
    }

    /// 添加面
    pub fn add_face(&mut self, surface: SurfaceGeometry, outer_loop: LoopId) -> FaceId {
        let id = FaceId(self.faces.len());
        self.faces.push(BRepFace::new(id, surface, outer_loop));
        id
    }

    /// 添加壳体
    pub fn add_shell(&mut self, closed: bool) -> ShellId {
        let id = ShellId(self.shells.len());
        self.shells.push(BRepShell::new(id, closed));
        id
    }

    /// 添加实体
    pub fn add_solid(&mut self, outer_shell: ShellId) -> usize {
        let id = self.solids.len();
        self.solids.push(BRepSolid::new(outer_shell));
        id
    }

    /// 获取顶点
    pub fn get_vertex(&self, id: VertexId) -> Option<&BRepVertex> {
        self.vertices.get(id.0)
    }

    /// 获取边
    pub fn get_edge(&self, id: EdgeId) -> Option<&BRepEdge> {
        self.edges.get(id.0)
    }

    /// 获取环
    pub fn get_loop(&self, id: LoopId) -> Option<&BRepLoop> {
        self.loops.get(id.0)
    }

    /// 获取面
    pub fn get_face(&self, id: FaceId) -> Option<&BRepFace> {
        self.faces.get(id.0)
    }

    /// 获取壳体
    pub fn get_shell(&self, id: ShellId) -> Option<&BRepShell> {
        self.shells.get(id.0)
    }

    /// 获取实体
    pub fn get_solid(&self, id: usize) -> Option<&BRepSolid> {
        self.solids.get(id)
    }

    /// 获取可变顶点
    pub fn get_vertex_mut(&mut self, id: VertexId) -> Option<&mut BRepVertex> {
        self.vertices.get_mut(id.0)
    }

    /// 获取可变边
    pub fn get_edge_mut(&mut self, id: EdgeId) -> Option<&mut BRepEdge> {
        self.edges.get_mut(id.0)
    }

    /// 获取可变环
    pub fn get_loop_mut(&mut self, id: LoopId) -> Option<&mut BRepLoop> {
        self.loops.get_mut(id.0)
    }

    /// 获取可变面
    pub fn get_face_mut(&mut self, id: FaceId) -> Option<&mut BRepFace> {
        self.faces.get_mut(id.0)
    }

    /// 获取可变壳体
    pub fn get_shell_mut(&mut self, id: ShellId) -> Option<&mut BRepShell> {
        self.shells.get_mut(id.0)
    }

    /// 获取可变实体
    pub fn get_solid_mut(&mut self, id: usize) -> Option<&mut BRepSolid> {
        self.solids.get_mut(id)
    }

    /// 计算拓扑统计信息
    pub fn statistics(&self) -> BRepStatistics {
        BRepStatistics {
            num_vertices: self.vertices.len(),
            num_edges: self.edges.len(),
            num_loops: self.loops.len(),
            num_faces: self.faces.len(),
            num_shells: self.shells.len(),
            num_solids: self.solids.len(),
            num_pcurves: self.pcurves.len(),
        }
    }
}

impl Default for BRepTopology {
    fn default() -> Self {
        Self::new()
    }
}

/// B-Rep 统计信息
#[derive(Debug, Clone, Copy)]
pub struct BRepStatistics {
    /// 顶点数量
    pub num_vertices: usize,
    /// 边数量
    pub num_edges: usize,
    /// 环数量
    pub num_loops: usize,
    /// 面数量
    pub num_faces: usize,
    /// 壳体数量
    pub num_shells: usize,
    /// 实体数量
    pub num_solids: usize,
    /// 面边参数曲线数量。
    pub num_pcurves: usize,
}
