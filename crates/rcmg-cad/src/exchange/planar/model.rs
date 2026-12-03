//! 协议无关的二维交换文档。

use alloc::{string::String, vec::Vec};

use super::super::EmbeddedLengthUnit;

mod annotation;
mod dimension;
mod hatch;

pub use annotation::{
    PlanarMText, PlanarMTextAttachment, PlanarMTextDirection, PlanarMTextLineSpacing,
    PlanarMTextLineSpacingStyle, PlanarMTextOrientation, PlanarText, PlanarTextHorizontalAlignment,
    PlanarTextVerticalAlignment,
};
pub use dimension::{
    PlanarDimension, PlanarDimensionAssociation, PlanarDimensionKind, PlanarDimensionPoint,
    PlanarDimensionPointRole,
};
pub use hatch::{PlanarHatch, PlanarHatchEdge, PlanarHatchFill, PlanarHatchLoop};

/// 二维交换诊断的严重级别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarExchangeSeverity {
    /// 不影响数据完整性的提示信息。
    Information,
    /// 表示发生语义降级或数据可能不完整。
    Warning,
}

/// 二维交换过程中产生的结构化诊断。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanarExchangeDiagnostic {
    /// 诊断严重级别。
    pub severity: PlanarExchangeSeverity,
    /// 可供机器处理的稳定诊断码。
    pub code: &'static str,
    /// 面向用户的诊断说明。
    pub message: String,
    /// 关联的源实体标识；文档级诊断为空。
    pub source_id: Option<String>,
}

/// 带 DXF bulge 圆弧参数的二维多段线顶点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarPolylineVertex {
    /// 顶点二维坐标。
    pub point: [f64; 2],
    /// DXF bulge，等于圆弧四分之一扫掠角的正切。
    pub bulge: f64,
}

/// 协议无关的二维实体几何。
#[derive(Debug, Clone, PartialEq)]
pub enum PlanarEntityGeometry {
    /// 单个二维点。
    Point {
        /// 点坐标。
        point: [f64; 2],
    },
    /// 有限二维线段。
    Line {
        /// 起点坐标。
        start: [f64; 2],
        /// 终点坐标。
        end: [f64; 2],
    },
    /// 从原点沿给定方向延伸的射线。
    Ray {
        /// 射线原点。
        origin: [f64; 2],
        /// 射线方向向量。
        direction: [f64; 2],
    },
    /// 经过参考点并沿给定方向双向延伸的直线。
    InfiniteLine {
        /// 直线上的参考点。
        origin: [f64; 2],
        /// 直线方向向量。
        direction: [f64; 2],
    },
    /// 二维圆。
    Circle {
        /// 圆心坐标。
        center: [f64; 2],
        /// 圆半径。
        radius: f64,
    },
    /// 以角度参数定义的圆弧。
    Arc {
        /// 圆心坐标。
        center: [f64; 2],
        /// 圆弧半径。
        radius: f64,
        /// 起始参数角，单位为度。
        start_degrees: f64,
        /// 终止参数角，单位为度。
        end_degrees: f64,
    },
    /// 可包含 bulge 圆弧段的多段线。
    Polyline {
        /// 按连接顺序排列的顶点。
        vertices: Vec<PlanarPolylineVertex>,
        /// 是否闭合最后一个顶点与首顶点。
        closed: bool,
    },
    /// 椭圆或椭圆弧。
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
    },
    /// 二维有理或非有理 B 样条曲线。
    Spline {
        /// 样条次数。
        degree: usize,
        /// 控制点序列。
        control_points: Vec<[f64; 2]>,
        /// 非递减节点向量。
        knots: Vec<f64>,
        /// 控制点权重；非有理样条可为空。
        weights: Vec<f64>,
        /// 曲线是否闭合。
        closed: bool,
    },
    /// 块定义的二维实例。
    Insert {
        /// 被实例化的块名称。
        block_name: String,
        /// 块基点映射到的插入坐标。
        insertion: [f64; 2],
        /// X、Y 方向缩放因子。
        scale: [f64; 2],
        /// 实例旋转角，单位为度。
        rotation_degrees: f64,
        /// 矩形阵列列数。
        columns: usize,
        /// 矩形阵列行数。
        rows: usize,
        /// 相邻列间距。
        column_spacing: f64,
        /// 相邻行间距。
        row_spacing: f64,
    },
    /// 单行文字实体。
    Text(PlanarText),
    /// 多行富文字实体。
    MText(PlanarMText),
    /// 结构模型已定义；DXF 适配器未完整保持尺寸关联前禁止导入或写出。
    Dimension(PlanarDimension),
    /// 结构模型已定义；DXF 适配器未完整保持边界与图案语义前禁止导入或写出。
    Hatch(PlanarHatch),
}

/// 带来源和图层信息的二维交换实体。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarExchangeEntity {
    /// 源协议中的稳定实体标识。
    pub source_id: String,
    /// 实体所属图层名称。
    pub layer: String,
    /// 协议无关几何及注释数据。
    pub geometry: PlanarEntityGeometry,
}

/// 可被插入实体复用的二维块定义。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarBlockDefinition {
    /// 块名称。
    pub name: String,
    /// 块局部坐标系中的基点。
    pub base_point: [f64; 2],
    /// 块内实体。
    pub entities: Vec<PlanarExchangeEntity>,
}

/// 协议无关的完整二维交换文档。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlanarExchangeDocument {
    /// 源文档声明的长度单位；未声明时为空。
    pub embedded_unit: Option<EmbeddedLengthUnit>,
    /// 文档内可复用块定义。
    pub blocks: Vec<PlanarBlockDefinition>,
    /// 模型空间顶层实体。
    pub entities: Vec<PlanarExchangeEntity>,
    /// 导入、转换或写出阶段产生的诊断。
    pub diagnostics: Vec<PlanarExchangeDiagnostic>,
}
