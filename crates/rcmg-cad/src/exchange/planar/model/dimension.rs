//! 尺寸关联的协议无关结构边界。

use alloc::{string::String, vec::Vec};

use super::{PlanarMTextAttachment, PlanarMTextLineSpacing};

/// 二维尺寸的几何定义类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarDimensionKind {
    /// 带显式旋转角的线性尺寸。
    RotatedLinear,
    /// 尺寸线平行于两个测量点连线的对齐尺寸。
    Aligned,
    /// 由两条直线定义的角度尺寸。
    AngularTwoLine,
    /// 由顶点和两个射线点定义的角度尺寸。
    AngularThreePoint,
    /// 半径尺寸。
    Radius,
    /// 直径尺寸。
    Diameter,
    /// X 方向坐标尺寸。
    OrdinateX,
    /// Y 方向坐标尺寸。
    OrdinateY,
}

/// 尺寸定义点在协议记录中的语义角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarDimensionPointRole {
    /// DXF 组码 10/20。
    Definition,
    /// DXF 组码 11/21。
    TextMidpoint,
    /// DXF 组码 12/22。
    CloneInsertion,
    /// DXF 组码 13/23。
    ExtensionOne,
    /// DXF 组码 14/24。
    ExtensionTwo,
    /// DXF 组码 15/25。
    DefinitionTwo,
    /// DXF 组码 16/26。
    DimensionArc,
}

/// 一个带语义角色的二维尺寸定义点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarDimensionPoint {
    /// 定义点的尺寸语义角色。
    pub role: PlanarDimensionPointRole,
    /// 定义点坐标。
    pub point: [f64; 2],
}

/// 尺寸与被测实体之间的关联状态。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanarDimensionAssociation {
    /// 尺寸仅保留几何定义，不关联源实体。
    NonAssociative,
    /// DIMASSOC 位于 DXF OBJECTS 段；写出前必须具备稳定实体句柄映射。
    Associative {
        /// 被关联对象的协议句柄。
        object_handle: String,
        /// 指示被引用子元素的协议位掩码。
        reference_mask: u8,
    },
}

/// 协议无关的二维关联尺寸。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarDimension {
    /// 尺寸几何类型。
    pub kind: PlanarDimensionKind,
    /// 按角色组织的尺寸定义点。
    pub points: Vec<PlanarDimensionPoint>,
    /// 尺寸样式名称。
    pub style: String,
    /// 承载尺寸图形的匿名块名称。
    pub anonymous_block: Option<String>,
    /// 覆盖自动测量文字的显示内容。
    pub text_override: Option<String>,
    /// 源协议记录的尺寸版本号。
    pub version: u8,
    /// 匿名块是否仅归本尺寸所有。
    pub block_exclusive: bool,
    /// 文字位置是否由用户显式指定。
    pub text_position_user_defined: bool,
    /// 尺寸文字的锚定位置。
    pub text_attachment: PlanarMTextAttachment,
    /// 尺寸文字的行距设置。
    pub line_spacing: PlanarMTextLineSpacing,
    /// 尺寸文字旋转角，单位为度。
    pub text_rotation_degrees: Option<f64>,
    /// 尺寸水平方向角，单位为度。
    pub horizontal_direction_degrees: Option<f64>,
    /// 源协议记录的实际测量值。
    pub actual_measurement: Option<f64>,
    /// 旋转线性尺寸的尺寸线角度，单位为度。
    pub rotation_degrees: Option<f64>,
    /// 尺寸界线倾斜角，单位为度。
    pub oblique_degrees: Option<f64>,
    /// 半径或直径尺寸的引线长度。
    pub leader_length: Option<f64>,
    /// 尺寸与源实体的关联信息。
    pub association: PlanarDimensionAssociation,
}
