//! 填充边界、边类型与图案的协议无关结构边界。

use alloc::{string::String, vec::Vec};

use super::PlanarPolylineVertex;

/// 填充边界环中的解析边类型。
#[derive(Debug, Clone, PartialEq)]
pub enum PlanarHatchEdge {
    /// 有限直线边。
    Line {
        /// 起点坐标。
        start: [f64; 2],
        /// 终点坐标。
        end: [f64; 2],
    },
    /// 圆弧边。
    Arc {
        /// 圆心坐标。
        center: [f64; 2],
        /// 圆弧半径。
        radius: f64,
        /// 起始参数角，单位为度。
        start_degrees: f64,
        /// 终止参数角，单位为度。
        end_degrees: f64,
        /// 是否按逆时针方向遍历圆弧。
        counter_clockwise: bool,
    },
    /// 椭圆弧边。
    Ellipse {
        /// 椭圆中心。
        center: [f64; 2],
        /// 从中心指向长轴端点的向量。
        major_axis: [f64; 2],
        /// 短轴长度与长轴长度之比。
        ratio: f64,
        /// 起始椭圆参数。
        start_parameter: f64,
        /// 终止椭圆参数。
        end_parameter: f64,
        /// 是否按逆时针方向遍历椭圆弧。
        counter_clockwise: bool,
    },
    /// B 样条边。
    Spline {
        /// 样条次数。
        degree: usize,
        /// 是否使用有理权重。
        rational: bool,
        /// 是否采用周期参数化。
        periodic: bool,
        /// 非递减节点向量。
        knots: Vec<f64>,
        /// 控制点序列。
        control_points: Vec<[f64; 2]>,
        /// 控制点权重。
        weights: Vec<f64>,
    },
}

/// 一个填充边界环的编码方式和岛层级标记。
#[derive(Debug, Clone, PartialEq)]
pub enum PlanarHatchLoop {
    /// 由带 bulge 的多段线编码边界环。
    Polyline {
        /// 按连接顺序排列的边界顶点。
        vertices: Vec<PlanarPolylineVertex>,
        /// 多段线是否闭合。
        closed: bool,
        /// 是否为整个填充区域的外部边界。
        external: bool,
        /// 是否为当前岛层级的最外层边界。
        outermost: bool,
    },
    /// 由独立解析边编码边界环。
    Edges {
        /// 按连接顺序排列的解析边。
        edges: Vec<PlanarHatchEdge>,
        /// 是否为整个填充区域的外部边界。
        external: bool,
        /// 是否为当前岛层级的最外层边界。
        outermost: bool,
    },
}

/// 填充区域的实心或线型图案定义。
#[derive(Debug, Clone, PartialEq)]
pub enum PlanarHatchFill {
    /// 使用实心填充。
    Solid,
    /// 使用命名线型图案填充。
    Pattern {
        /// 图案定义名称。
        name: String,
        /// 图案整体旋转角，单位为度。
        angle_degrees: f64,
        /// 图案线距缩放因子。
        scale: f64,
        /// 是否同时生成正交的第二组图案线。
        double: bool,
    },
}

/// 由边界环、岛语义和填充样式组成的二维填充实体。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarHatch {
    /// 按源协议顺序保存的边界环。
    pub loops: Vec<PlanarHatchLoop>,
    /// 填充样式。
    pub fill: PlanarHatchFill,
    /// 边界是否与源几何保持关联。
    pub associative: bool,
}
