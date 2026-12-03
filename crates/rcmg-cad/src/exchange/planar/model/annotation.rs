//! 二维文字实体的协议无关结构模型。

use alloc::string::String;

/// 单行文字相对对齐点的水平对齐方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarTextHorizontalAlignment {
    /// 插入点位于文字左侧。
    Left,
    /// 文字在两个对齐点之间居中。
    Center,
    /// 插入点位于文字右侧。
    Right,
    /// 文字在两个点间等比缩放并对齐。
    Aligned,
    /// 文字的水平与垂直中点对齐给定点。
    Middle,
    /// 文字在两个点间仅调整宽度因子以适配。
    Fit,
}

/// 单行文字相对对齐点的垂直对齐方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarTextVerticalAlignment {
    /// 以文字基线对齐。
    Baseline,
    /// 以文字包围框底边对齐。
    Bottom,
    /// 以文字包围框垂直中线对齐。
    Middle,
    /// 以文字包围框顶边对齐。
    Top,
}

/// 协议无关的单行文字实体。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarText {
    /// 保留 DXF 控制序列，不在交换层解释或改写文字内容。
    pub value: String,
    /// 主插入点坐标。
    pub insertion: [f64; 2],
    /// 需要第二对齐点的模式所使用的坐标。
    pub alignment_point: Option<[f64; 2]>,
    /// 名义文字高度。
    pub height: f64,
    /// 文字基线旋转角，单位为度。
    pub rotation_degrees: f64,
    /// 字形水平方向缩放因子。
    pub width_factor: f64,
    /// 字形倾斜角，单位为度。
    pub oblique_degrees: f64,
    /// 文字样式名称。
    pub style: String,
    /// 水平对齐方式。
    pub horizontal_alignment: PlanarTextHorizontalAlignment,
    /// 垂直对齐方式。
    pub vertical_alignment: PlanarTextVerticalAlignment,
    /// 是否沿局部 X 方向镜像字形。
    pub mirrored_x: bool,
    /// 是否沿局部 Y 方向镜像字形。
    pub mirrored_y: bool,
}

/// 多行文字基线的方向定义方式。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PlanarMTextOrientation {
    /// 以相对 X 轴的角度定义，单位为度。
    RotationDegrees(f64),
    /// 以二维方向向量定义。
    Direction([f64; 2]),
}

/// 多行文字包围框相对插入点的锚定位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarMTextAttachment {
    /// 左上角锚定。
    TopLeft,
    /// 顶边中点锚定。
    TopCenter,
    /// 右上角锚定。
    TopRight,
    /// 左边中点锚定。
    MiddleLeft,
    /// 包围框中心锚定。
    MiddleCenter,
    /// 右边中点锚定。
    MiddleRight,
    /// 左下角锚定。
    BottomLeft,
    /// 底边中点锚定。
    BottomCenter,
    /// 右下角锚定。
    BottomRight,
}

/// 多行文字的排版推进方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarMTextDirection {
    /// 每行从左向右排版。
    LeftToRight,
    /// 各列从上向下排版。
    TopToBottom,
    /// 由文字样式决定排版方向。
    ByStyle,
}

/// 多行文字的行距解释方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanarMTextLineSpacingStyle {
    /// 行距可为容纳较高字形而增大。
    AtLeast,
    /// 始终使用指定行距因子。
    Exact,
}

/// 多行文字的行距设置。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlanarMTextLineSpacing {
    /// 行距解释方式。
    pub style: PlanarMTextLineSpacingStyle,
    /// 相对标准行高的行距因子。
    pub factor: f64,
}

/// 协议无关的多行富文字实体。
#[derive(Debug, Clone, PartialEq)]
pub struct PlanarMText {
    /// 保留内联格式控制序列及换行标记，确保内容可往返。
    pub value: String,
    /// 文字包围框锚点坐标。
    pub insertion: [f64; 2],
    /// 名义字高。
    pub nominal_height: f64,
    /// 自动换行使用的参考宽度。
    pub reference_width: f64,
    /// 文字基线方向。
    pub orientation: PlanarMTextOrientation,
    /// 包围框相对插入点的锚定位置。
    pub attachment: PlanarMTextAttachment,
    /// 文字排版推进方向。
    pub drawing_direction: PlanarMTextDirection,
    /// 文字样式名称。
    pub style: String,
    /// 行距设置。
    pub line_spacing: PlanarMTextLineSpacing,
}
