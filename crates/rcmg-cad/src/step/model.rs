//! STEP 交换实体和值对象。

use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// STEP 实体类型
#[derive(Debug, Clone)]
pub enum StepEntity {
    /// 笛卡尔点 CARTESIAN_POINT('name', (x, y, z))
    CartesianPoint {
        /// 实体名称
        name: String,
        /// 坐标
        coords: XYZ<f32>,
    },
    /// 方向 DIRECTION('name', (x, y, z))
    Direction {
        /// 实体名称
        name: String,
        /// 方向向量
        dir: XYZ<f32>,
    },
    /// 向量 VECTOR('name', #dir, magnitude)
    Vector {
        /// 实体名称
        name: String,
        /// 方向引用
        direction: i32,
        /// 向量长度
        magnitude: f32,
    },
    /// 直线 LINE('name', #point, #vector)
    Line {
        /// 实体名称
        name: String,
        /// 起点引用
        point: i32,
        /// 方向引用
        direction: i32,
    },
    /// 圆 CIRCLE('name', #axis, radius)
    Circle {
        /// 实体名称
        name: String,
        /// 轴放置引用
        axis: i32,
        /// 半径
        radius: f32,
    },
    /// 轴放置 AXIS2_PLACEMENT_3D('name', #location, #axis, #ref_direction)
    Axis2Placement3D {
        /// 实体名称
        name: String,
        /// 位置引用
        location: i32,
        /// 轴方向引用
        axis: Option<i32>,
        /// 参考方向引用
        ref_direction: Option<i32>,
    },

    // ===== B-Rep 拓扑实体 =====
    /// 顶点点 VERTEX_POINT('name', #point)
    VertexPoint { name: String, point: i32 },

    /// 边曲线 EDGE_CURVE('name', #start_vertex, #end_vertex, #curve, .T.)
    EdgeCurve {
        name: String,
        start_vertex: i32,
        end_vertex: i32,
        curve: i32,
        same_sense: bool,
    },

    /// 定向边 ORIENTED_EDGE('name', *, *, #edge, .T.)
    OrientedEdge {
        name: String,
        edge: i32,
        orientation: bool,
    },

    /// 边环 EDGE_LOOP('name', (#edge1, #edge2, ...))
    EdgeLoop { name: String, edges: Vec<i32> },

    /// 面边界 FACE_BOUND('name', #loop, .T.)
    FaceBound {
        name: String,
        bound: i32,
        orientation: bool,
    },

    /// 面外边界 FACE_OUTER_BOUND('name', #loop, .T.)
    FaceOuterBound {
        name: String,
        bound: i32,
        orientation: bool,
    },

    /// 高级面 ADVANCED_FACE('name', (#bound1, #bound2, ...), #surface, .T.)
    AdvancedFace {
        name: String,
        bounds: Vec<i32>,
        surface: i32,
        same_sense: bool,
    },

    /// 闭合壳体 CLOSED_SHELL('name', (#face1, #face2, ...))
    ClosedShell { name: String, faces: Vec<i32> },

    /// 开放壳体 OPEN_SHELL('name', (#face1, #face2, ...))
    OpenShell { name: String, faces: Vec<i32> },

    /// 流形实体 B-Rep MANIFOLD_SOLID_BREP('name', #shell)
    ManifoldSolidBrep { name: String, outer: i32 },

    /// 平面 PLANE('name', #position)
    Plane { name: String, position: i32 },

    /// 圆柱面 CYLINDRICAL_SURFACE('name', #position, radius)
    CylindricalSurface {
        name: String,
        position: i32,
        radius: f32,
    },

    /// 球面 SPHERICAL_SURFACE('name', #position, radius)
    SphericalSurface {
        name: String,
        position: i32,
        radius: f32,
    },

    /// 圆锥面 CONICAL_SURFACE('name', #position, radius, semi_angle)
    ConicalSurface {
        name: String,
        position: i32,
        radius: f32,
        semi_angle: f32,
    },

    /// 环面 TOROIDAL_SURFACE('name', #position, major_radius, minor_radius)
    ToroidalSurface {
        name: String,
        position: i32,
        major_radius: f32,
        minor_radius: f32,
    },

    /// B 样条曲线 B_SPLINE_CURVE_WITH_KNOTS
    BSplineCurve {
        name: String,
        degree: i32,
        control_points: Vec<i32>,
        knots: Vec<f32>,
        multiplicities: Vec<i32>,
    },

    /// B 样条曲面 B_SPLINE_SURFACE_WITH_KNOTS
    BSplineSurface {
        name: String,
        u_degree: i32,
        v_degree: i32,
        control_points: Vec<Vec<i32>>,
        u_knots: Vec<f32>,
        v_knots: Vec<f32>,
        u_multiplicities: Vec<i32>,
        v_multiplicities: Vec<i32>,
    },
}

/// STEP 文件及其稳定实体编号映射。
#[derive(Debug, Clone)]
pub struct StepFile {
    pub(super) entities: BTreeMap<i32, StepEntity>,
    pub(super) source_entity_count: usize,
    pub(super) embedded_length_unit: Option<(String, f64)>,
    pub(super) product_name: Option<String>,
}

impl StepFile {
    /// 创建空的 STEP 文件。
    pub fn new() -> Self {
        Self {
            entities: BTreeMap::new(),
            source_entity_count: 0,
            embedded_length_unit: None,
            product_name: None,
        }
    }
}

impl Default for StepFile {
    fn default() -> Self { Self::new() }
}

impl StepEntity {
    /// 返回协议实体携带的原始名称。
    pub fn name(&self) -> &str {
        match self {
            Self::CartesianPoint { name, .. }
            | Self::Direction { name, .. }
            | Self::Vector { name, .. }
            | Self::Line { name, .. }
            | Self::Circle { name, .. }
            | Self::Axis2Placement3D { name, .. }
            | Self::VertexPoint { name, .. }
            | Self::EdgeCurve { name, .. }
            | Self::OrientedEdge { name, .. }
            | Self::EdgeLoop { name, .. }
            | Self::FaceBound { name, .. }
            | Self::FaceOuterBound { name, .. }
            | Self::AdvancedFace { name, .. }
            | Self::ClosedShell { name, .. }
            | Self::OpenShell { name, .. }
            | Self::ManifoldSolidBrep { name, .. }
            | Self::Plane { name, .. }
            | Self::CylindricalSurface { name, .. }
            | Self::SphericalSurface { name, .. }
            | Self::ConicalSurface { name, .. }
            | Self::ToroidalSurface { name, .. }
            | Self::BSplineCurve { name, .. }
            | Self::BSplineSurface { name, .. } => name,
        }
    }
}
