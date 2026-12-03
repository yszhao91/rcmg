use alloc::{string::String, vec::Vec};

use serde::{Deserialize, Serialize};

use crate::pmi::PmiSemantic;

/// AP242 应用协议版本。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ap242ApplicationProtocol {
    /// AP242 第一版。
    Edition1,
    /// AP242 第二版。
    #[default]
    Edition2,
    /// AP242 第三版。
    Edition3,
}

/// PMI 交换一致性级别。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ap242PmiMode {
    /// 仅交换机器可读语义 PMI。
    #[default]
    Semantic,
    /// 同时交换语义 PMI 与关联呈现。
    SemanticAndPresentation,
}

/// PMI 关联的形状方面角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ap242ShapeAspectRole {
    /// 顶点或拓扑点。
    Vertex,
    /// 边或曲线边界。
    Edge,
    /// 面或曲面区域。
    Face,
    /// 完整特征。
    Feature,
    /// 实体或闭合体。
    Solid,
    /// 装配组件实例。
    Component,
    /// 基准目标。
    DatumTarget,
}

/// 从 PMI 到 AP242 shape aspect 的稳定关联。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ap242ShapeAspectReference {
    /// 来源文档或装配的稳定标识。
    pub source_id: String,
    /// 持久拓扑名称或组件实例路径。
    pub persistent_name: String,
    /// 关联对象的几何角色。
    pub role: Ap242ShapeAspectRole,
}

/// PMI 图形呈现及引线坐标。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ap242PmiPresentation {
    /// 标注平面原点。
    pub origin: [f64; 3],
    /// 标注平面法向。
    pub normal: [f64; 3],
    /// 标注文字基线方向。
    pub text_direction: [f64; 3],
    /// 相邻文字行基线的模型空间距离，亦作为 placeholder 字符尺度。
    #[serde(default = "default_line_spacing")]
    pub line_spacing: f64,
    /// 类型化模型空间引线，可表达多引线、端点符号和曲面锚定。
    #[serde(default)]
    pub leader_lines: Vec<Ap242LeaderLine>,
}

const fn default_line_spacing() -> f64 { 3.5 }

/// AP242 Edition 3 占位引线类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ap242LeaderLineKind {
    /// 从标注区域指向模型曲面。
    AnnotationToModel,
    /// 在两个标注区域之间连接。
    AnnotationToAnnotation,
    /// 依附于一条主模型引线。
    Auxiliary {
        /// 控制该辅助引线的主引线索引。
        controlling_leader: usize,
    },
}

/// AP242 引线点符号。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ap242LeaderPointSymbol {
    /// 空心圆形端点符号。
    Circle,
    /// 实心点端点符号。
    Dot,
    /// 成对内向正向箭头。
    InternalPairForwardArrowhead,
    /// 成对内向反向箭头。
    InternalPairReverseArrowhead,
    #[default]
    /// 不显示端点符号。
    None,
    /// 沿引线正方向的箭头。
    PositiveArrowhead,
    /// 三角形端点符号。
    Triangle,
}

/// 一条引线中的有序点及可选曲面锚定。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ap242LeaderPoint {
    /// 引线点在模型坐标系中的位置。
    pub position: [f64; 3],
    #[serde(default)]
    /// 该点显示的端点符号。
    pub symbol: Ap242LeaderPointSymbol,
    #[serde(default)]
    /// 点所依附的曲面形状特征；无关联时为空。
    pub associated_surface: Option<Ap242ShapeAspectReference>,
}

/// AP242 Edition 3 类型化占位引线。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ap242LeaderLine {
    /// 引线在标注语义中的角色。
    pub kind: Ap242LeaderLineKind,
    /// 按折线顺序排列的引线点。
    pub points: Vec<Ap242LeaderPoint>,
}

/// 一个语义 PMI 及其 AP242 关联数据。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ap242PmiItem {
    /// PMI 稳定标识。
    pub id: String,
    /// 人类可读名称。
    pub name: String,
    /// RCMG 唯一 PMI 语义来源。
    pub semantic: PmiSemantic,
    /// 关联的 shape aspects。
    #[serde(default)]
    pub targets: Vec<Ap242ShapeAspectReference>,
    /// 可选图形呈现。
    #[serde(default)]
    pub presentation: Option<Ap242PmiPresentation>,
}

/// 保存视图的投影方式。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ap242ViewProjection {
    /// 平行投影。
    Parallel,
    /// 以相机中心为投影中心的透视投影。
    Central,
}

/// AP242 `camera_model_d3` 的业务无关相机参数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ap242SavedViewCamera {
    /// 视图参考坐标系原点，即相机投影点的世界坐标。
    pub position: [f64; 3],
    /// 视图参考坐标系 Z 轴，从相机指向目标。
    pub view_direction: [f64; 3],
    /// 视图参考坐标系 X 轴，表示屏幕水平方向。
    pub horizontal_direction: [f64; 3],
    /// 保存视图采用的投影方式。
    pub projection: Ap242ViewProjection,
    /// 正值，控制模型显示距离和缩放。
    pub view_plane_distance: f64,
    /// 前裁剪平面到相机参考面的有符号距离。
    pub front_plane_distance: f64,
    /// 后裁剪平面到相机参考面的有符号距离。
    pub back_plane_distance: f64,
    /// 视窗宽度和高度，使用几何表示上下文的长度单位。
    pub window_size: [f64; 2],
}

/// 一个命名保存视图及其显示的 PMI 子集。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ap242SavedView {
    /// 保存视图的稳定标识。
    pub id: String,
    /// 面向用户的视图名称。
    pub name: String,
    /// 保存的相机与裁剪参数。
    pub camera: Ap242SavedViewCamera,
    #[serde(default)]
    /// 在该视图中可见的 PMI 标识集合。
    pub visible_pmi_ids: Vec<String>,
    #[serde(default)]
    /// 是否为文档打开时采用的默认视图。
    pub is_default: bool,
}

/// 一个产品的 AP242 PMI 交换包。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ap242PmiPackage {
    /// AP242 产品稳定标识。
    pub product_id: String,
    /// 应用协议版本。
    #[serde(default)]
    pub protocol: Ap242ApplicationProtocol,
    /// PMI 一致性级别。
    #[serde(default)]
    pub mode: Ap242PmiMode,
    /// PMI 条目；编码前按稳定 ID 排序。
    #[serde(default)]
    pub items: Vec<Ap242PmiItem>,
    /// 命名视图独立于 PMI 项，使用稳定 ID 引用要显示的 annotation plane。
    #[serde(default)]
    pub saved_views: Vec<Ap242SavedView>,
}

/// AP242 PMI 交换诊断代码。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ap242PmiDiagnosticCode {
    /// 产品或 PMI ID 为空。
    EmptyId,
    /// PMI ID 重复。
    DuplicateId,
    /// RCMG PMI 语义无效。
    InvalidSemantic,
    /// 非说明类 PMI 缺少形状关联。
    MissingTarget,
    /// 形状关联字段无效。
    InvalidTarget,
    /// 要求呈现但条目没有呈现。
    MissingPresentation,
    /// 呈现坐标系或引线无效。
    InvalidPresentation,
    /// 应用协议版本不能表达请求的 PMI 模式。
    IncompatibleProtocol,
    /// 基准定义标识重复。
    DuplicateDatum,
    /// 几何公差引用了未定义基准。
    MissingDatum,
    /// 保存视图 ID 重复。
    DuplicateSavedView,
    /// 保存视图名称、相机坐标系或视窗无效。
    InvalidSavedView,
    /// 保存视图引用了不存在的 PMI。
    MissingSavedViewItem,
    /// 同一产品定义了多个默认视图。
    MultipleDefaultViews,
}

/// AP242 PMI 单条诊断。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ap242PmiDiagnostic {
    /// 相关 PMI ID；包级错误为空。
    pub item_id: Option<String>,
    /// 稳定诊断代码。
    pub code: Ap242PmiDiagnosticCode,
    /// 中文诊断消息。
    pub message: String,
}

/// AP242 PMI 包校验结果。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ap242PmiValidation {
    /// 是否满足交换合同。
    pub valid: bool,
    /// 按输入顺序产生的确定性诊断。
    pub diagnostics: Vec<Ap242PmiDiagnostic>,
}
