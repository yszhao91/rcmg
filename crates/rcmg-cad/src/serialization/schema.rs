//! 序列化数据模式定义
//!
//! 定义文档、特征、参数等的序列化格式

// 本文件是稳定的持久化协议映射。字段名称与 serde 名称共同构成格式规范，
// 逐字段重复注释会掩盖版本兼容审查，因此在此边界集中豁免字段文档 lint。
#![allow(missing_docs)]

use alloc::collections::BTreeMap;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use serde::{Deserialize, Serialize};

/// 序列化错误
#[derive(Debug)]
pub enum SerializationError {
    /// 格式错误
    FormatError(String),
    /// IO 错误
    IoError(String),
    /// 版本不兼容
    VersionMismatch { expected: String, found: String },
    /// 数据损坏
    CorruptedData(String),
}

/// 文档序列化模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentSchema {
    /// 文件格式版本
    pub version: String,
    /// 文档元数据
    pub metadata: DocumentMetadata,
    /// 参数表
    pub parameters: Vec<ParameterSchema>,
    /// 特征树
    pub features: Vec<FeatureSchema>,
    /// 特征依赖关系
    pub dependencies: Vec<DependencySchema>,
}

/// 文档元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocumentMetadata {
    /// 文档名称
    pub name: String,
    /// 创建时间（ISO 8601 格式）
    pub created_at: String,
    /// 修改时间（ISO 8601 格式）
    pub modified_at: String,
    /// 作者
    pub author: Option<String>,
    /// 描述
    pub description: Option<String>,
    /// 单位系统（mm, cm, m, inch 等）
    pub units: String,
    /// 自定义属性
    pub custom_properties: BTreeMap<String, String>,
}

/// 参数序列化模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterSchema {
    /// 参数 ID
    pub id: String,
    /// 参数名称
    pub name: String,
    /// 参数值
    pub value: ParameterValueSchema,
    /// 描述
    pub description: Option<String>,
}

/// 参数值模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParameterValueSchema {
    Float(f32),
    Integer(i32),
    Boolean(bool),
    String(String),
}

/// 特征序列化模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureSchema {
    /// 特征 ID
    pub id: String,
    /// 特征类型
    pub feature_type: String,
    /// 特征名称
    pub name: Option<String>,
    /// 特征状态
    pub state: FeatureStateSchema,
    /// 特征参数
    pub parameters: BTreeMap<String, FeatureParameterSchema>,
    /// 几何数据（可选，用于缓存）
    pub geometry: Option<GeometrySchema>,
}

/// 特征状态模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FeatureStateSchema {
    Valid,
    Invalid,
    Suppressed,
    Error { message: String },
}

/// 特征参数模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum FeatureParameterSchema {
    /// 常量值
    Constant { value: f32 },
    /// 参数引用
    Parameter { id: String },
    /// 表达式
    Expression { expr: ExpressionSchema },
}

/// 表达式序列化模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ExpressionSchema {
    Constant {
        value: f32,
    },
    /// 双精度常量，装配和专业 CAD 参数默认写入该变体。
    Constant64 {
        value: f64,
    },
    Parameter {
        id: String,
    },
    Add {
        left: Box<ExpressionSchema>,
        right: Box<ExpressionSchema>,
    },
    Subtract {
        left: Box<ExpressionSchema>,
        right: Box<ExpressionSchema>,
    },
    Multiply {
        left: Box<ExpressionSchema>,
        right: Box<ExpressionSchema>,
    },
    Divide {
        left: Box<ExpressionSchema>,
        right: Box<ExpressionSchema>,
    },
    Power {
        base: Box<ExpressionSchema>,
        exponent: Box<ExpressionSchema>,
    },
    Negate {
        expr: Box<ExpressionSchema>,
    },
    Sin {
        expr: Box<ExpressionSchema>,
    },
    Cos {
        expr: Box<ExpressionSchema>,
    },
    Tan {
        expr: Box<ExpressionSchema>,
    },
    Sqrt {
        expr: Box<ExpressionSchema>,
    },
    Abs {
        expr: Box<ExpressionSchema>,
    },
}

/// 依赖关系模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencySchema {
    /// 依赖源特征 ID
    pub from: String,
    /// 依赖目标特征 ID
    pub to: String,
}

/// 几何数据模式（简化版，用于缓存）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GeometrySchema {
    /// 几何类型
    pub geometry_type: String,
    /// 顶点数据
    pub vertices: Vec<[f32; 3]>,
    /// 面数据（三角形索引）
    pub faces: Vec<[u32; 3]>,
    /// 边界框
    pub bounding_box: Option<BoundingBoxSchema>,
}

/// 边界框模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoundingBoxSchema {
    pub min: [f32; 3],
    pub max: [f32; 3],
}

impl DocumentSchema {
    /// 创建新的文档模式
    pub fn new(name: String, units: String) -> Self {
        Self {
            version: super::version::CURRENT_ASSEMBLY_SCHEMA_VERSION.to_string(),
            metadata: DocumentMetadata {
                name,
                created_at: "".to_string(), // 实际使用时应填充当前时间
                modified_at: "".to_string(),
                author: None,
                description: None,
                units,
                custom_properties: BTreeMap::new(),
            },
            parameters: Vec::new(),
            features: Vec::new(),
            dependencies: Vec::new(),
        }
    }

    /// 验证文档模式
    pub fn validate(&self) -> Result<(), SerializationError> {
        // 版本必须可解析且处于当前读取器明确支持的范围内。
        super::version::validate_assembly_schema_version(&self.version).map_err(|error| {
            SerializationError::FormatError(error.to_string())
        })?;

        // 检查特征 ID 唯一性
        let mut feature_ids = alloc::collections::BTreeSet::new();
        for feature in &self.features {
            if !feature_ids.insert(&feature.id) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Duplicate feature ID: {}",
                    feature.id
                )));
            }
        }

        // 检查参数 ID 唯一性
        let mut param_ids = alloc::collections::BTreeSet::new();
        for param in &self.parameters {
            if !param_ids.insert(&param.id) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Duplicate parameter ID: {}",
                    param.id
                )));
            }
        }

        // 检查依赖关系有效性
        for dep in &self.dependencies {
            if !feature_ids.contains(&dep.from) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Invalid dependency: feature {} not found",
                    dep.from
                )));
            }
            if !feature_ids.contains(&dep.to) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Invalid dependency: feature {} not found",
                    dep.to
                )));
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_document_schema_creation() {
        let doc = DocumentSchema::new("test_doc".to_string(), "mm".to_string());
        assert_eq!(
            doc.version,
            super::super::version::CURRENT_ASSEMBLY_SCHEMA_VERSION
        );
        assert_eq!(doc.metadata.name, "test_doc");
        assert_eq!(doc.metadata.units, "mm");
    }

    #[test]
    fn test_document_validation() {
        let mut doc = DocumentSchema::new("test".to_string(), "mm".to_string());
        assert!(doc.validate().is_ok());

        // 添加重复的特征 ID
        doc.features.push(FeatureSchema {
            id: "feat1".to_string(),
            feature_type: "extrude".to_string(),
            name: None,
            state: FeatureStateSchema::Valid,
            parameters: BTreeMap::new(),
            geometry: None,
        });
        doc.features.push(FeatureSchema {
            id: "feat1".to_string(),
            feature_type: "revolve".to_string(),
            name: None,
            state: FeatureStateSchema::Valid,
            parameters: BTreeMap::new(),
            geometry: None,
        });

        assert!(doc.validate().is_err());
    }

    #[test]
    fn test_parameter_value_schema() {
        let float_val = ParameterValueSchema::Float(core::f32::consts::PI);
        let _int_val = ParameterValueSchema::Integer(42);
        let _bool_val = ParameterValueSchema::Boolean(true);
        let _str_val = ParameterValueSchema::String("test".to_string());

        // 测试序列化（需要 serde_json）
        #[cfg(feature = "std")]
        {
            let json = serde_json::to_string(&float_val).unwrap();
            assert!(json.contains("Float"));
        }
    }
}

// ============================================================================
// 装配体序列化 Schema
// ============================================================================

/// 装配体序列化模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblySchema {
    /// 文件格式版本
    pub version: String,
    /// 装配体元数据
    pub metadata: AssemblyMetadataSchema,
    /// 零件库（零件定义）
    pub part_library: Vec<PartLibraryEntrySchema>,
    /// 组件实例
    pub components: Vec<ComponentSchema>,
    /// 配合约束
    pub mates: Vec<MateSchema>,
    /// 装配树结构
    pub tree: AssemblyTreeSchema,
    /// 装配特征
    pub features: Vec<AssemblyFeatureSchema>,
    /// 配置列表
    pub configurations: Vec<ConfigurationSchema>,
    /// 当前激活的配置 ID
    pub active_configuration: Option<String>,
    /// 装配与拆卸工艺序列。
    #[serde(default)]
    pub sequences: Vec<super::AssemblySequenceSchema>,
}

/// 装配体元数据模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyMetadataSchema {
    /// 装配体名称
    pub name: String,
    /// 创建时间（ISO 8601 格式）
    pub created_at: Option<String>,
    /// 修改时间（ISO 8601 格式）
    pub modified_at: Option<String>,
    /// 作者
    pub author: Option<String>,
    /// 描述
    pub description: Option<String>,
    /// 单位系统
    pub units: String,
    /// 自定义属性
    pub custom_properties: BTreeMap<String, String>,
}

/// 零件库条目模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PartLibraryEntrySchema {
    /// 零件 ID
    pub id: String,
    /// 零件引用
    pub reference: PartReferenceSchema,
}

/// 零件引用模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PartReferenceSchema {
    /// 标准件或企业零件库目录项
    Catalog {
        /// 跨文档稳定目录 ID
        catalog_id: String,
    },
    /// 外部文件引用
    External {
        /// 文件路径
        path: String,
        /// 文件格式
        format: String,
    },
    /// 内部定义（嵌入式零件）
    Internal {
        /// 零件数据（Base64 编码）
        data: String,
    },
    /// 参数化零件
    Parametric {
        /// 生成器名称
        generator: String,
        /// 参数表
        parameters: BTreeMap<String, f32>,
    },
}

/// 组件实例模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentSchema {
    /// 组件 ID
    pub id: String,
    /// 组件名称
    pub name: String,
    /// 引用的零件 ID
    pub part_id: String,
    /// 变换矩阵（4x4，列主序）
    pub transform: TransformSchema,
    /// 是否固定
    pub is_fixed: bool,
    /// 是否可见
    pub is_visible: bool,
    /// 是否抑制
    pub is_suppressed: bool,
    /// 自定义属性
    pub properties: BTreeMap<String, String>,
}

/// 变换模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransformSchema {
    /// 平移向量 [x, y, z]
    pub translation: [f32; 3],
    /// 旋转四元数 [x, y, z, w]
    pub rotation: [f32; 4],
    /// 缩放因子（可选，默认 1.0）
    pub scale: Option<f32>,
}

/// 配合约束模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MateSchema {
    /// 配合 ID
    pub id: String,
    /// 配合名称
    pub name: String,
    /// 配合类型
    pub mate_type: MateTypeSchema,
    /// 配合实体
    pub entities: Vec<MateEntitySchema>,
    /// 配合状态
    pub status: String,
    /// 是否启用
    pub enabled: bool,
    /// 是否为参考配合
    pub is_reference: bool,
    /// 优先级
    pub priority: i32,
    /// 配合创建时捕获的相对坐标架或运动相位。
    #[serde(default)]
    pub reference_state: Option<MateReferenceStateSchema>,
}

/// 配合参考状态的稳定序列化表示。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MateReferenceStateSchema {
    #[serde(default)]
    pub relative_frame: Option<MateReferenceFrameSchema>,
    #[serde(default)]
    pub scalar_offset: Option<f32>,
}

/// 不依赖矩阵布局或四元数分支的参考坐标架表示。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MateReferenceFrameSchema {
    pub origin: [f32; 3],
    pub x_axis: [f32; 3],
    pub y_axis: [f32; 3],
    pub z_axis: [f32; 3],
}

/// 配合类型模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MateTypeSchema {
    /// 标准配合
    Standard(StandardMateSchema),
    /// 机械配合
    Mechanical(MechanicalMateSchema),
    /// 高级配合
    Advanced(AdvancedMateSchema),
}

/// 标准配合模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StandardMateSchema {
    /// 重合配合
    Coincident { alignment: String },
    /// 同轴配合
    Concentric { alignment: String },
    /// 距离配合
    Distance {
        distance: f32,
        alignment: String,
        flip_dimension: bool,
    },
    /// 平行配合
    Parallel { alignment: String },
    /// 垂直配合
    Perpendicular,
    /// 相切配合
    Tangent {
        alignment: String,
        #[serde(default)]
        contact_mode: TangentContactModeSchema,
    },
    /// 角度配合
    Angle {
        angle: f32,
        alignment: String,
        flip_dimension: bool,
    },
    /// 锁定配合
    Lock,
    /// 完全固定配合。
    Fixed,
    /// 同心同轴配合。
    CoaxialConcentric { alignment: String },
}

/// 机械配合模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MechanicalMateSchema {
    /// 齿轮配合
    Gear { ratio: f32, reverse: bool },
    /// 凸轮配合
    Cam { cam_type: String },
    /// 铰链配合
    Hinge,
    /// 带角度限制的铰链配合。
    HingeWithLimits { minimum: f32, maximum: f32 },
    /// 滑块配合
    Slider,
    /// 带距离限制的滑块配合。
    SliderWithLimits { minimum: f32, maximum: f32 },
    /// 螺旋配合
    Screw { pitch: f32, right_handed: bool },
    /// 万向节配合
    UniversalJoint,
    /// 齿轮齿条配合
    RackPinion { pitch_diameter: f32, reverse: bool },
}

/// 高级配合模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AdvancedMateSchema {
    /// 对称配合
    Symmetric,
    /// 宽度配合
    Width { centering: bool },
    /// 路径配合
    Path { distance: f32, pitch: f32 },
    /// 线性耦合配合
    LinearCoupler { ratio: f32 },
    /// 距离或角度限制。
    Limit { limit_type: String, minimum: f32, maximum: f32 },
    /// 轮廓中心配合。
    ProfileCenter,
    /// 多轮皮带或链条配合。
    BeltChain { belt_length: f32 },
    /// 凸轮从动件配合。
    CamFollower,
}

/// 配合实体模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MateEntitySchema {
    /// 组件 ID
    pub component_id: String,
    /// 实体类型
    pub entity_type: String,
    /// 实体 ID（面、边、顶点的索引）
    pub entity_id: u32,
    /// 完整 64 位稳定实体 ID；旧文档缺失时回退到 `entity_id`。
    #[serde(default)]
    pub stable_entity_id: Option<u64>,
    /// 临时点或方向实体携带的向量值。
    #[serde(default)]
    pub vector: Option<[f32; 3]>,
    /// 几何数据（可选，用于缓存）
    pub geometry: Option<MateGeometrySchema>,
}

/// 配合几何数据模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MateGeometrySchema {
    /// 点
    Point { position: [f32; 3] },
    /// 直线/轴线
    Line {
        origin: [f32; 3],
        direction: [f32; 3],
    },
    /// 平面
    Plane { origin: [f32; 3], normal: [f32; 3] },
    /// 圆柱面
    Cylindrical {
        origin: [f32; 3],
        axis: [f32; 3],
        radius: f32,
    },
    /// 球面
    Spherical { center: [f32; 3], radius: f32 },
    /// 圆锥面
    Conical {
        apex: [f32; 3],
        axis: [f32; 3],
        half_angle: f32,
    },
    /// 环面。
    Toroidal { center: [f32; 3], axis: [f32; 3], major_radius: f32, minor_radius: f32 },
    /// 任意参数曲面的稳定接触采样。
    SurfaceSample {
        point: [f32; 3],
        normal: [f32; 3],
        #[serde(default)]
        normal_curvature: Option<f32>,
    },
    /// 圆或圆弧。
    Circular { center: [f32; 3], normal: [f32; 3], radius: f32 },
    /// 独立轴线；与普通直线分开保存其装配语义。
    Axis {
        origin: [f32; 3],
        direction: [f32; 3],
    },
}

/// 相切接触拓扑的稳定序列化表示。
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub enum TangentContactModeSchema {
    /// 外切，目标距离为半径之和。
    #[default]
    External,
    /// 内切，目标距离为半径之差的绝对值。
    Internal,
}

/// 装配树模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyTreeSchema {
    /// 根节点
    pub root: TreeNodeSchema,
}

/// 树节点模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TreeNodeSchema {
    /// 节点 ID
    pub id: String,
    /// 节点类型（Assembly 或 Component）
    pub node_type: String,
    /// 节点名称
    pub name: String,
    /// 子节点
    pub children: Vec<TreeNodeSchema>,
    /// 配合约束 ID 列表
    pub mates: Vec<String>,
    /// 子装配实例 ID；根装配和非实例化装配定义为空。
    #[serde(default)]
    pub occurrence_id: Option<String>,
}

/// 装配特征模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AssemblyFeatureSchema {
    /// 装配孔
    Hole(AssemblyHoleSchema),
    /// 装配阵列
    Pattern(AssemblyPatternSchema),
    /// 装配切除
    Cut(AssemblyCutSchema),
    /// 焊接特征
    Weld(WeldFeatureSchema),
    /// 装配镜像
    Mirror(AssemblyMirrorSchema),
}

/// 装配孔模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyHoleSchema {
    pub name: String,
    pub hole_type: String, // "Simple", "Countersink", "Counterbore", "Threaded"
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub diameter: ParametricValueSchema,
    pub depth: ParametricValueSchema,
    pub affected_components: Vec<String>,
}

/// 装配阵列模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyPatternSchema {
    pub name: String,
    pub pattern_type: PatternTypeSchema,
    pub source_component: String,
    pub count: ParametricValueSchema,
}

/// 阵列类型模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PatternTypeSchema {
    Linear {
        direction: [f32; 3],
        spacing: ParametricValueSchema,
    },
    Circular {
        axis_position: [f32; 3],
        axis_direction: [f32; 3],
        angle_spacing: ParametricValueSchema,
    },
    Rectangular {
        direction1: [f32; 3],
        spacing1: ParametricValueSchema,
        count1: ParametricValueSchema,
        direction2: [f32; 3],
        spacing2: ParametricValueSchema,
        count2: ParametricValueSchema,
    },
}

/// 装配切除模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyCutSchema {
    pub name: String,
    pub cut_type: CutTypeSchema,
    pub position: [f32; 3],
    pub direction: [f32; 3],
    pub affected_components: Vec<String>,
}

/// 切除类型模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CutTypeSchema {
    Extrude {
        depth: ParametricValueSchema,
        profile: Vec<[f32; 3]>,
    },
    Revolve {
        angle: ParametricValueSchema,
        axis: [f32; 3],
        profile: Vec<[f32; 3]>,
    },
    Sweep {
        path: Vec<[f32; 3]>,
        profile: Vec<[f32; 3]>,
    },
}

/// 焊接特征模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeldFeatureSchema {
    pub name: String,
    pub weld_type: WeldTypeSchema,
    pub component1: String,
    pub component2: String,
    pub position: [f32; 3],
    pub direction: [f32; 3],
}

/// 焊接类型模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum WeldTypeSchema {
    Fillet {
        leg_size: ParametricValueSchema,
        length: ParametricValueSchema,
    },
    Butt {
        width: ParametricValueSchema,
        length: ParametricValueSchema,
    },
    Spot {
        diameter: ParametricValueSchema,
    },
}

/// 装配镜像模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssemblyMirrorSchema {
    pub name: String,
    pub source_component: String,
    pub plane_position: [f32; 3],
    pub plane_normal: [f32; 3],
}

/// 参数化值模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ParametricValueSchema {
    Constant(f32),
    Parameter(String),
    Expression(String),
    /// 结构化表达式 AST。
    ExpressionAst(ExpressionSchema),
}

/// 配置模式
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigurationSchema {
    /// 配置 ID
    pub id: String,
    /// 配置名称
    pub name: String,
    /// 描述
    pub description: Option<String>,
    /// 抑制的组件 ID 列表
    pub suppressed_components: Vec<String>,
    /// 抑制的配合 ID 列表
    pub suppressed_mates: Vec<String>,
    /// 参数覆盖
    pub parameter_overrides: BTreeMap<String, f32>,
    /// 完整类型配置参数。
    #[serde(default)]
    pub parameters: BTreeMap<String, ConfigurationValueSchema>,
}

/// 配置参数的稳定序列化值。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ConfigurationValueSchema {
    /// 浮点值。
    Float(f32),
    /// 整数值。
    Integer(i32),
    /// 布尔值。
    Boolean(bool),
    /// 字符串值。
    String(String),
}

impl AssemblySchema {
    /// 创建新的装配体模式
    pub fn new(name: String) -> Self {
        Self {
            version: super::version::CURRENT_ASSEMBLY_SCHEMA_VERSION.to_string(),
            metadata: AssemblyMetadataSchema {
                name,
                created_at: None,
                modified_at: None,
                author: None,
                description: None,
                units: "mm".to_string(),
                custom_properties: BTreeMap::new(),
            },
            part_library: Vec::new(),
            components: Vec::new(),
            mates: Vec::new(),
            tree: AssemblyTreeSchema {
                root: TreeNodeSchema {
                    id: "root".to_string(),
                    node_type: "Assembly".to_string(),
                    name: "Root".to_string(),
                    children: Vec::new(),
                    mates: Vec::new(),
                    occurrence_id: None,
                },
            },
            features: Vec::new(),
            configurations: Vec::new(),
            active_configuration: None,
            sequences: Vec::new(),
        }
    }

    /// 验证装配体模式
    pub fn validate(&self) -> Result<(), SerializationError> {
        // 检查版本
        if self.version.is_empty() {
            return Err(SerializationError::FormatError(
                "Missing version".to_string(),
            ));
        }

        // 检查组件 ID 唯一性
        let mut component_ids = alloc::collections::BTreeSet::new();
        for component in &self.components {
            if !component_ids.insert(&component.id) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Duplicate component ID: {}",
                    component.id
                )));
            }
        }

        // 检查配合 ID 唯一性
        let mut mate_ids = alloc::collections::BTreeSet::new();
        for mate in &self.mates {
            if !mate_ids.insert(&mate.id) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Duplicate mate ID: {}",
                    mate.id
                )));
            }
        }

        // 检查零件库 ID 唯一性
        let mut part_ids = alloc::collections::BTreeSet::new();
        for part in &self.part_library {
            if !part_ids.insert(&part.id) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Duplicate part ID: {}",
                    part.id
                )));
            }
        }

        // 检查组件引用的零件是否存在
        for component in &self.components {
            if !part_ids.contains(&component.part_id) {
                return Err(SerializationError::FormatError(alloc::format!(
                    "Component {} references non-existent part {}",
                    component.id,
                    component.part_id
                )));
            }
        }

        // 检查配合引用的组件是否存在
        for mate in &self.mates {
            for entity in &mate.entities {
                if !component_ids.contains(&entity.component_id) {
                    return Err(SerializationError::FormatError(alloc::format!(
                        "Mate {} references non-existent component {}",
                        mate.id,
                        entity.component_id
                    )));
                }
            }
        }

        Ok(())
    }
}
