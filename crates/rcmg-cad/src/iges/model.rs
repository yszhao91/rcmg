//! IGES 协议实体和值对象。

use alloc::{collections::BTreeMap, string::String, vec::Vec};
use rcmg_core::XYZ;

use crate::iges_conic::IgesConicArc;
use crate::iges_global::IgesGlobalSection;
use crate::iges_topology_entities::{
    IgesEdgeEntry, IgesLoopUse, IgesOrientedFace, IgesOrientedShell,
};
use crate::iges_transform::IgesTransformation;

/// IGES 实体类型
#[derive(Debug, Clone)]
pub enum IgesEntity {
    /// 点实体（Type 116）
    Point {
        /// 实体序号
        sequence: i32,
        /// 坐标
        coords: XYZ<f32>,
    },
    /// 直线实体（Type 110）
    Line {
        /// 实体序号
        sequence: i32,
        /// 起点
        start: XYZ<f32>,
        /// 终点
        end: XYZ<f32>,
    },
    /// 圆弧实体（Type 100）
    CircularArc {
        /// 实体序号
        sequence: i32,
        /// 圆心
        center: XYZ<f32>,
        /// 起点
        start: XYZ<f32>,
        /// 终点
        end: XYZ<f32>,
    },
    /// 二次曲线弧（Type 104）。
    ConicArc(IgesConicArc),
    /// NURBS 曲线（Type 126）
    NurbsCurve {
        /// 实体序号
        sequence: i32,
        /// 次数
        degree: i32,
        /// 控制点数量
        num_control_points: i32,
        /// 控制点
        control_points: Vec<XYZ<f32>>,
        /// 权重
        weights: Vec<f32>,
        /// 节点向量
        knots: Vec<f32>,
        /// 参数范围起点
        u_min: f32,
        /// 参数范围终点
        u_max: f32,
    },
    /// NURBS 曲面（Type 128）
    NurbsSurface {
        /// 实体序号
        sequence: i32,
        /// U 方向次数
        u_degree: i32,
        /// V 方向次数
        v_degree: i32,
        /// U 方向控制点数量
        num_u_control_points: i32,
        /// V 方向控制点数量
        num_v_control_points: i32,
        /// 控制点网格（按行优先存储）
        control_points: Vec<Vec<XYZ<f32>>>,
        /// 权重网格
        weights: Vec<Vec<f32>>,
        /// U 方向节点向量
        u_knots: Vec<f32>,
        /// V 方向节点向量
        v_knots: Vec<f32>,
        /// U 参数范围
        u_range: (f32, f32),
        /// V 参数范围
        v_range: (f32, f32),
    },
    /// 平面（Type 108）
    Plane {
        /// 实体序号
        sequence: i32,
        /// 平面方程系数 A
        a: f32,
        /// 平面方程系数 B
        b: f32,
        /// 平面方程系数 C
        c: f32,
        /// 平面方程系数 D
        d: f32,
        /// 边界曲线引用
        boundary_curve: Option<i32>,
    },
    /// 圆柱面（Type 192）
    CylindricalSurface {
        /// 实体序号
        sequence: i32,
        /// 轴线起点
        axis_point: XYZ<f32>,
        /// 轴线方向
        axis_direction: XYZ<f32>,
        /// 半径
        radius: f32,
    },
    /// 球面（Type 196）
    SphericalSurface {
        /// 实体序号
        sequence: i32,
        /// 球心
        center: XYZ<f32>,
        /// 半径
        radius: f32,
    },
    /// 圆锥面（Type 194）
    ConicalSurface {
        /// 实体序号
        sequence: i32,
        /// 顶点
        apex: XYZ<f32>,
        /// 轴线方向
        axis_direction: XYZ<f32>,
        /// 半锥角（弧度）
        semi_angle: f32,
    },
    /// 圆环面（Type 198）
    ToroidalSurface {
        /// 实体序号
        sequence: i32,
        /// 中心点
        center: XYZ<f32>,
        /// 轴线方向
        axis_direction: XYZ<f32>,
        /// 主半径
        major_radius: f32,
        /// 次半径
        minor_radius: f32,
    },
    /// 修剪参数曲面（Type 144）
    TrimmedParametricSurface {
        /// 实体序号
        sequence: i32,
        /// 基础曲面引用
        surface: i32,
        /// 外边界曲线引用
        outer_boundary: i32,
        /// 内边界曲线引用列表
        inner_boundaries: Vec<i32>,
    },
    /// 复合曲线（Type 102）
    CompositeCurve {
        /// 实体序号
        sequence: i32,
        /// 子曲线引用列表
        curves: Vec<i32>,
    },
    /// 边界（Type 141）
    Boundary {
        /// 实体序号
        sequence: i32,
        /// 曲面引用
        surface: i32,
        /// 边界曲线引用列表
        curves: Vec<i32>,
    },
    /// 顶点列表（Type 502）。
    VertexList {
        /// Directory Entry 稳定序号。
        sequence: i32,
        /// 按 IGES 1-based 子索引排列的三维顶点。
        vertices: Vec<XYZ<f32>>,
    },
    /// 边列表（Type 504）。
    EdgeList {
        /// Directory Entry 稳定序号。
        sequence: i32,
        /// 按 IGES 1-based 子索引排列的共享边。
        edges: Vec<IgesEdgeEntry>,
    },
    /// 面边界环（Type 508）。
    Loop {
        /// Directory Entry 稳定序号。
        sequence: i32,
        /// 环中按连接顺序排列的边或顶点使用。
        uses: Vec<IgesLoopUse>,
    },
    /// B-Rep 面（Type 510）。
    Face {
        /// Directory Entry 稳定序号。
        sequence: i32,
        /// 基础曲面 Directory Entry 引用。
        surface: i32,
        /// 第一条环是否为外环。
        outer_loop_first: bool,
        /// Type 508 环引用。
        loops: Vec<i32>,
    },
    /// 开放或闭合壳（Type 514）。
    Shell {
        /// Directory Entry 稳定序号。
        sequence: i32,
        /// 为真表示 Type 514 Form 1 闭壳，Form 2 为开放壳。
        closed: bool,
        /// 壳中的有向面使用。
        faces: Vec<IgesOrientedFace>,
    },
    /// 流形实体 B-Rep（Type 186）。
    ManifoldSolidBrep {
        /// Directory Entry 稳定序号。
        sequence: i32,
        /// 实体外壳及其方向。
        outer_shell: IgesOrientedShell,
        /// 可选空腔内壳及其方向。
        void_shells: Vec<IgesOrientedShell>,
    },
}

/// IGES 文件及 Directory Entry 稳定编号映射。
#[derive(Debug, Clone)]
pub struct IgesFile {
    pub(super) entities: BTreeMap<i32, IgesEntity>,
    pub(super) header: String,
    pub(super) global: IgesGlobalSection,
    pub(super) transformations: BTreeMap<i32, IgesTransformation>,
    pub(super) transformation_references: BTreeMap<i32, i32>,
    pub(super) directory_metadata: BTreeMap<i32, IgesDirectoryMetadata>,
}

/// IGES Directory Entry 中与交换保真度相关的稳定元数据。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgesDirectoryMetadata {
    /// Directory Entry 的 level；零值按未声明处理。
    pub level: Option<i32>,
    /// 最多八字符的协议实体标签。
    pub label: Option<String>,
}

impl IgesFile {
    /// 创建空的 IGES 文件。
    pub fn new() -> Self {
        Self {
            entities: BTreeMap::new(),
            header: String::new(),
            global: IgesGlobalSection::default(),
            transformations: BTreeMap::new(),
            transformation_references: BTreeMap::new(),
            directory_metadata: BTreeMap::new(),
        }
    }
}

impl Default for IgesFile {
    fn default() -> Self { Self::new() }
}
