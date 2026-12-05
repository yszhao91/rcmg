//! 原精确拓扑元素及轻量构造方法。

use super::{CurveGeometry, EdgeId, FaceId, LoopId, ShellId, SurfaceGeometry, VertexId};
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 顶点（Vertex）
///
/// 表示 3D 空间中的一个点。
#[derive(Debug, Clone)]
pub struct BRepVertex {
    /// 顶点 ID
    pub id: VertexId,
    /// 几何位置
    pub point: XYZ<f32>,
    /// 容差
    pub tolerance: f32,
}

impl BRepVertex {
    /// 创建新顶点
    pub fn new(id: VertexId, point: XYZ<f32>) -> Self {
        Self {
            id,
            point,
            tolerance: 1e-6,
        }
    }

    /// 设置容差
    pub fn with_tolerance(mut self, tolerance: f32) -> Self {
        self.tolerance = tolerance;
        self
    }
}

/// 边（Edge）
///
/// 表示两个顶点之间的曲线段。
#[derive(Debug, Clone)]
pub struct BRepEdge {
    /// 边 ID
    pub id: EdgeId,
    /// 起点顶点 ID
    pub start_vertex: VertexId,
    /// 终点顶点 ID
    pub end_vertex: VertexId,
    /// 几何曲线
    pub curve: CurveGeometry,
    /// 参数范围 [t_start, t_end]
    pub parameter_range: (f32, f32),
    /// 前序Owner明确标记的退化边；普通闭曲线不能只因首尾同顶点而置位。
    /// 资格由产生标记的Owner负责，完整曲线/误差验证不能用此字段替代。
    pub degenerate: bool,
}

impl BRepEdge {
    /// 创建新边
    pub fn new(
        id: EdgeId,
        start_vertex: VertexId,
        end_vertex: VertexId,
        curve: CurveGeometry,
        parameter_range: (f32, f32),
    ) -> Self {
        Self {
            id,
            start_vertex,
            end_vertex,
            curve,
            parameter_range,
            degenerate: false,
        }
    }

    /// 写入调用方已确认的退化元数据；本方法不计算整段几何证明。
    pub fn mark_degenerate(mut self) -> Self {
        self.degenerate = true;
        self
    }

    /// 检查是否为退化边
    pub fn is_degenerate(&self) -> bool {
        self.degenerate
    }
}

/// 边使用（Edge Use）
///
/// 表示边在环中的使用方式（正向或反向）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeOrientation {
    /// 正向（与边的方向一致）
    Forward,
    /// 反向（与边的方向相反）
    Reversed,
}

/// 有向边（Oriented Edge）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrientedEdge {
    /// 边 ID
    pub edge_id: EdgeId,
    /// 方向
    pub orientation: EdgeOrientation,
}

impl OrientedEdge {
    /// 创建正向边
    pub fn forward(edge_id: EdgeId) -> Self {
        Self {
            edge_id,
            orientation: EdgeOrientation::Forward,
        }
    }

    /// 创建反向边
    pub fn reversed(edge_id: EdgeId) -> Self {
        Self {
            edge_id,
            orientation: EdgeOrientation::Reversed,
        }
    }
}

/// 环（Loop）
///
/// 表示面边界上的一个闭合曲线，由有序的有向边组成。
#[derive(Debug, Clone)]
pub struct BRepLoop {
    /// 环 ID
    pub id: LoopId,
    /// 有向边列表（按顺序）
    pub edges: Vec<OrientedEdge>,
    /// 是否为外环
    pub is_outer: bool,
}

impl BRepLoop {
    /// 创建新环
    pub fn new(id: LoopId, is_outer: bool) -> Self {
        Self {
            id,
            edges: Vec::new(),
            is_outer,
        }
    }

    /// 添加有向边
    pub fn add_edge(&mut self, edge: OrientedEdge) {
        self.edges.push(edge);
    }

    /// 检查环是否闭合
    pub fn is_closed(&self) -> bool {
        // 简化检查：至少有一条边
        !self.edges.is_empty()
    }
}

/// 面方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceOrientation {
    /// 正向（法向量与曲面法向量一致）
    Forward,
    /// 反向（法向量与曲面法向量相反）
    Reversed,
}

/// 面（Face）
///
/// 表示由曲面和边界环定义的拓扑面。
#[derive(Debug, Clone)]
pub struct BRepFace {
    /// 面 ID
    pub id: FaceId,
    /// 几何曲面
    pub surface: SurfaceGeometry,
    /// 外环
    pub outer_loop: LoopId,
    /// 内边界，包含材料孔及已有退化记录；几何投影不删除这些原拓扑身份。
    pub inner_loops: Vec<LoopId>,
    /// 面方向
    pub orientation: FaceOrientation,
}

impl BRepFace {
    /// 创建新面
    pub fn new(id: FaceId, surface: SurfaceGeometry, outer_loop: LoopId) -> Self {
        Self {
            id,
            surface,
            outer_loop,
            inner_loops: Vec::new(),
            orientation: FaceOrientation::Forward,
        }
    }

    /// 添加内环（孔洞）
    pub fn add_inner_loop(&mut self, loop_id: LoopId) {
        self.inner_loops.push(loop_id);
    }

    /// 设置面方向
    pub fn with_orientation(mut self, orientation: FaceOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// 反转面方向
    pub fn reverse_orientation(&mut self) {
        self.orientation = match self.orientation {
            FaceOrientation::Forward => FaceOrientation::Reversed,
            FaceOrientation::Reversed => FaceOrientation::Forward,
        };
    }
}

/// 壳体（Shell）
///
/// 表示由面组成的封闭或开放表面。
#[derive(Debug, Clone)]
pub struct BRepShell {
    /// 壳体 ID
    pub id: ShellId,
    /// 面列表
    pub faces: Vec<FaceId>,
    /// 是否封闭
    pub closed: bool,
}

impl BRepShell {
    /// 创建新壳体
    pub fn new(id: ShellId, closed: bool) -> Self {
        Self {
            id,
            faces: Vec::new(),
            closed,
        }
    }

    /// 添加面
    pub fn add_face(&mut self, face_id: FaceId) {
        self.faces.push(face_id);
    }

    /// 检查是否为封闭壳体
    pub fn is_closed(&self) -> bool {
        self.closed
    }
}

/// 实体（Solid）
///
/// 表示由一个或多个壳体组成的 3D 实体。
#[derive(Debug, Clone)]
pub struct BRepSolid {
    /// 外壳体（必须封闭）
    pub outer_shell: ShellId,
    /// 内壳体（空腔，可选）
    pub inner_shells: Vec<ShellId>,
}

impl BRepSolid {
    /// 创建新实体
    pub fn new(outer_shell: ShellId) -> Self {
        Self {
            outer_shell,
            inner_shells: Vec::new(),
        }
    }

    /// 添加内壳体（空腔）
    pub fn add_inner_shell(&mut self, shell_id: ShellId) {
        self.inner_shells.push(shell_id);
    }
}
