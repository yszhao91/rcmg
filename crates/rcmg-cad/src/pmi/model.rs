//! 与显示载体无关的 PMI 语义模型。

use alloc::string::String;
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// 尺寸测量语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DimensionKind {
    /// 两个元素之间的线性距离。
    Linear,
    /// 两个方向之间的角度。
    Angular,
    /// 圆弧或球面的半径。
    Radius,
    /// 圆、圆柱或球面的直径。
    Diameter,
    /// 从统一原点测量的坐标尺寸。
    Ordinate,
}

/// 尺寸公差表达，数值均使用调用方声明的统一单位。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DimensionTolerance {
    /// 不声明独立尺寸公差。
    None,
    /// 对称正负公差。
    Symmetric {
        /// 名义值两侧相同的允许偏差绝对值。
        value: f64,
    },
    /// 相对名义值的上、下偏差。
    Deviation {
        /// 相对名义值的上偏差。
        upper: f64,
        /// 相对名义值的下偏差。
        lower: f64,
    },
    /// 绝对上、下极限尺寸。
    Limits {
        /// 允许的最大绝对尺寸。
        upper: f64,
        /// 允许的最小绝对尺寸。
        lower: f64,
    },
    /// ISO 或企业标准配合代号。
    Fit {
        /// 标准配合代号，例如 `H7/g6`。
        designation: String,
    },
}

/// 一个语义尺寸定义。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DimensionSpecification {
    /// 尺寸种类。
    pub kind: DimensionKind,
    /// 名义值。
    pub nominal: f64,
    /// 尺寸公差。
    pub tolerance: DimensionTolerance,
}

/// 最大、最小或独立实体要求。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MaterialCondition {
    /// 与实体边界无关。
    RegardlessOfFeatureSize,
    /// 最大实体要求。
    MaximumMaterialCondition,
    /// 最小实体要求。
    LeastMaterialCondition,
}

/// 几何公差带形状。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToleranceZoneShape {
    /// 两条线或两个平面之间的宽度。
    Width,
    /// 圆柱直径公差带。
    Diameter,
    /// 球形直径公差带。
    SphericalDiameter,
}

/// ISO 1101 与 ASME Y14.5 常用几何特征。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometricCharacteristic {
    /// 直线度。
    Straightness,
    /// 平面度。
    Flatness,
    /// 圆度。
    Circularity,
    /// 圆柱度。
    Cylindricity,
    /// 线轮廓度。
    ProfileOfLine,
    /// 面轮廓度。
    ProfileOfSurface,
    /// 倾斜度。
    Angularity,
    /// 垂直度。
    Perpendicularity,
    /// 平行度。
    Parallelism,
    /// 位置度。
    Position,
    /// 同轴度。
    Coaxiality,
    /// 对称度。
    Symmetry,
    /// 圆跳动。
    CircularRunout,
    /// 全跳动。
    TotalRunout,
}

impl GeometricCharacteristic {
    /// 是否属于不允许引用基准的形状公差。
    pub const fn is_form(self) -> bool {
        matches!(
            self,
            Self::Straightness | Self::Flatness | Self::Circularity | Self::Cylindricity
        )
    }

    /// 是否属于轮廓公差。
    pub const fn is_profile(self) -> bool {
        matches!(self, Self::ProfileOfLine | Self::ProfileOfSurface)
    }

    /// 是否必须引用至少一个基准。
    pub const fn requires_datum(self) -> bool {
        matches!(
            self,
            Self::Angularity
                | Self::Perpendicularity
                | Self::Parallelism
                | Self::Position
                | Self::Coaxiality
                | Self::Symmetry
                | Self::CircularRunout
                | Self::TotalRunout
        )
    }
}

/// 特征控制框中的一个有序基准引用。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatumReference {
    /// 基准标识符，例如 `A` 或 `A1`。
    pub identifier: String,
    /// 基准实体条件修饰符。
    pub material_condition: Option<MaterialCondition>,
}

/// 模型中的基准特征定义。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DatumDefinition {
    /// 基准标识符。
    pub identifier: String,
    /// 被标注的稳定模型引用。
    pub target_reference: String,
}

/// 完整特征控制框语义。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeometricToleranceFrame {
    /// 几何特征符号。
    pub characteristic: GeometricCharacteristic,
    /// 公差值。
    pub tolerance: f64,
    /// 公差带形状。
    pub zone_shape: ToleranceZoneShape,
    /// 被控要素实体条件。
    pub material_condition: Option<MaterialCondition>,
    /// 主、次、第三基准的有序列表。
    pub datums: Vec<DatumReference>,
    /// 投影公差带高度。
    pub projected_zone_height: Option<f64>,
    /// 是否应用自由状态修饰符。
    pub free_state: bool,
    /// 是否应用相切平面修饰符。
    pub tangent_plane: bool,
    /// 轮廓公差带非对称偏移。
    pub unequal_profile_offset: Option<f64>,
}

/// 表面纹理方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceLay {
    /// 平行纹理。
    Parallel,
    /// 垂直纹理。
    Perpendicular,
    /// 交叉纹理。
    Crossed,
    /// 多向纹理。
    Multidirectional,
    /// 近似同心圆纹理。
    Circular,
    /// 径向纹理。
    Radial,
    /// 无明确方向的颗粒纹理。
    Particulate,
}

/// ISO 1302 风格表面纹理要求。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurfaceTextureSpecification {
    /// 算术平均粗糙度 Ra。
    pub roughness_ra: f64,
    /// 轮廓最大高度 Rz。
    pub roughness_rz: Option<f64>,
    /// 取样长度。
    pub sampling_length: Option<f64>,
    /// 加工余量。
    pub machining_allowance: Option<f64>,
    /// 是否要求去除材料。
    pub material_removal_required: Option<bool>,
    /// 表面纹理方向。
    pub lay: Option<SurfaceLay>,
    /// 加工方法或处理说明。
    pub process: Option<String>,
}

/// 焊缝基本类型。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "name", rename_all = "snake_case")]
pub enum WeldType {
    /// 角焊缝。
    Fillet,
    /// 方形坡口焊缝。
    SquareGroove,
    /// V 形坡口焊缝。
    VGroove,
    /// 单边 V 形坡口焊缝。
    BevelGroove,
    /// U 形坡口焊缝。
    UGroove,
    /// J 形坡口焊缝。
    JGroove,
    /// 喇叭形 V 坡口焊缝。
    FlareV,
    /// 喇叭形单边坡口焊缝。
    FlareBevel,
    /// 塞焊。
    Plug,
    /// 槽焊。
    Slot,
    /// 点焊。
    Spot,
    /// 缝焊。
    Seam,
    /// 螺柱焊。
    Stud,
    /// 堆焊。
    Surfacing,
    /// 企业或交换格式扩展焊缝类型。
    Other(String),
}

/// 箭头侧与另一侧语义。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeldSide {
    /// 箭头侧。
    Arrow,
    /// 非箭头侧。
    Other,
    /// 两侧。
    Both,
}

/// 焊缝轮廓。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeldContour {
    /// 平齐轮廓。
    Flush,
    /// 凸形轮廓。
    Convex,
    /// 凹形轮廓。
    Concave,
}

/// ISO 2553/AWS 风格焊接要求。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeldSpecification {
    /// 基本焊缝类型。
    pub weld_type: WeldType,
    /// 焊缝所在侧。
    pub side: WeldSide,
    /// 焊脚、熔深或标准规定的尺寸。
    pub size: Option<f64>,
    /// 焊缝长度。
    pub length: Option<f64>,
    /// 间断焊节距。
    pub pitch: Option<f64>,
    /// 焊后轮廓。
    pub contour: Option<WeldContour>,
    /// 是否为全周焊。
    pub all_around: bool,
    /// 是否为现场焊。
    pub field_weld: bool,
    /// 焊接工艺或规范引用。
    pub process_reference: Option<String>,
}

/// 可由工程图、3D PMI、交换格式和检查计划共享的语义对象。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "definition", rename_all = "snake_case")]
pub enum PmiSemantic {
    /// 语义尺寸。
    Dimension(DimensionSpecification),
    /// 基准特征。
    Datum(DatumDefinition),
    /// 特征控制框。
    GeometricTolerance(GeometricToleranceFrame),
    /// 表面纹理要求。
    SurfaceTexture(SurfaceTextureSpecification),
    /// 焊接要求。
    Weld(WeldSpecification),
    /// 自由文本制造说明。
    Note(String),
}
