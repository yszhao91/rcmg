//! 可注册、事务式、保留子形演化历史的精确 B-Rep 特征协议。

extern crate alloc;

use alloc::{boxed::Box, string::String, vec::Vec};
use core::fmt;
use rcmg_core::XYZ;
use rcmg_topo::{
    BRepTopology, ExactBRepValidationOptions, compact_exact_solid_brep,
    validate_exact_brep,
};

use crate::{
    ExactSolidAuditOptions, ExactSolidAuditReport, ExactSubshapeReference,
    ExactSubshapeReferenceError, audit_exact_solid,
};

#[cfg(test)]
mod tests;

/// 精确实体特征类别。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactFeatureKind {
    #[doc = "圆角特征。"]
    Fillet,
    #[doc = "倒角特征。"]
    Chamfer,
    #[doc = "壳子形状、抽壳特征或结果元素。"]
    Shell,
    #[doc = "拔模特征。"]
    Draft,
}

/// 圆角截面半径规律。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactRadiusLaw {
    /// 整条边使用恒定半径。
    Constant(f32),
    /// 使用沿边分布的半径站点。
    Stations(Vec<ExactRadiusStation>),
}

impl ExactRadiusLaw {
    /// 在归一化边参数上按分段线性规律计算半径。
    pub fn radius_at(&self, parameter: f32) -> Option<f32> {
        if !parameter.is_finite() || !(0.0..=1.0).contains(&parameter) {
            return None;
        }
        match self {
            Self::Constant(radius) => positive(*radius).then_some(*radius),
            Self::Stations(stations) if radius_stations_valid(stations) => {
                let upper = stations.partition_point(|station| station.parameter < parameter);
                if upper == 0 {
                    return Some(stations[0].radius);
                }
                if upper == stations.len() {
                    return Some(stations[stations.len() - 1].radius);
                }
                let first = stations[upper - 1];
                let second = stations[upper];
                let span = second.parameter - first.parameter;
                let factor = (parameter - first.parameter) / span;
                Some(first.radius + (second.radius - first.radius) * factor)
            }
            Self::Stations(_) => None,
        }
    }
}

/// 变半径圆角上的一个归一化站点。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExactRadiusStation {
    #[doc = "半径律中的归一化参数。"]
    pub parameter: f32,
    #[doc = "圆角半径或半径律。"]
    pub radius: f32,
}

/// 曲面连接连续性要求。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactBlendContinuity {
    #[doc = "要求 G1 切向连续。"]
    TangentG1,
    #[doc = "要求 G2 曲率连续。"]
    CurvatureG2,
}

/// 多边汇合处的圆角过渡策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactFilletCornerMode {
    #[doc = "采用滚珠式圆角汇合。"]
    RollingBall,
    #[doc = "采用退让式圆角汇合。"]
    Setback,
    #[doc = "采用光顺补片处理圆角汇合。"]
    SmoothPatch,
}

/// 精确圆角定义。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactFilletDefinition {
    /// 参与特征操作的边引用。
    pub edges: Vec<ExactSubshapeReference>,
    /// 圆角半径或半径律。
    pub radius: ExactRadiusLaw,
    /// 圆角要求的连续性等级。
    pub continuity: ExactBlendContinuity,
    /// 多边汇合处的圆角构造模式。
    pub corner_mode: ExactFilletCornerMode,
    /// 是否沿相切边链传播选择。
    pub tangent_propagation: bool,
}

/// 精确倒角尺寸方式。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExactChamferMode {
    #[doc = "两侧使用相同距离的倒角。"]
    EqualDistance(f32),
    #[doc = "以两个独立距离定义倒角。"]
    TwoDistances(f32, f32),
    #[doc = "以距离和角度定义倒角。"]
    DistanceAngle(f32, f32),
}

/// 精确倒角定义。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactChamferDefinition {
    /// 参与特征操作的边引用。
    pub edges: Vec<ExactSubshapeReference>,
    /// 特征的尺寸定义模式。
    pub mode: ExactChamferMode,
    /// 是否翻转倒角方向。
    pub flip: bool,
    /// 是否沿相切边链传播选择。
    pub tangent_propagation: bool,
}

/// 偏置面连接策略。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactOffsetJoin {
    #[doc = "求交阶段失败。"]
    Intersection,
    #[doc = "以圆弧连接偏置边界。"]
    Arc,
}

/// 精确抽壳定义。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExactShellPlacement {
    /// 保留原外表面，向内生成空腔。
    Inward,
    /// 向外生成新外表面，保留原表面作为空腔边界。
    Outward,
    /// 以原表面为中面，厚度向内外各分配一半。
    MidPlane,
}

/// 精确抽壳定义。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactShellDefinition {
    /// 抽壳时移除的开口面。
    pub removed_faces: Vec<ExactSubshapeReference>,
    /// 加厚或抽壳厚度。
    pub thickness: f32,
    /// 壳厚度相对原面的放置方式。
    pub placement: ExactShellPlacement,
    /// 偏置边界的连接方式。
    pub join: ExactOffsetJoin,
}

/// 精确拔模中性元素。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactDraftNeutral {
    #[doc = "平面曲面或平面中性几何。"]
    Plane {
        #[doc = "平面上的参考原点。"]
        origin: XYZ<f32>,
        #[doc = "平面的单位法向。"]
        normal: XYZ<f32>,
    },
    /// 以面集合定义中性几何。
    Faces(Vec<ExactSubshapeReference>),
}

/// 精确拔模定义。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactDraftDefinition {
    /// 参与操作的面引用。
    pub faces: Vec<ExactSubshapeReference>,
    /// 拔模保持不动的中性几何。
    pub neutral: ExactDraftNeutral,
    /// 拔模的拉伸方向。
    pub pull_direction: XYZ<f32>,
    /// 拔模角，单位为弧度。
    pub angle_radians: f32,
    /// 是否沿相切边链传播选择。
    pub tangent_propagation: bool,
}

/// 一个可序列化到命令层的精确特征定义。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactFeatureDefinition {
    /// 圆角特征。
    Fillet(ExactFilletDefinition),
    /// 倒角特征。
    Chamfer(ExactChamferDefinition),
    /// 壳子形状、抽壳特征或结果元素。
    Shell(ExactShellDefinition),
    /// 拔模特征。
    Draft(ExactDraftDefinition),
}

impl ExactFeatureDefinition {
    /// 返回元素、定义或内核的语义类别。
    pub fn kind(&self) -> ExactFeatureKind {
        match self {
            Self::Fillet(_) => ExactFeatureKind::Fillet,
            Self::Chamfer(_) => ExactFeatureKind::Chamfer,
            Self::Shell(_) => ExactFeatureKind::Shell,
            Self::Draft(_) => ExactFeatureKind::Draft,
        }
    }
}

/// 一个输入子形在特征执行后的演化记录。
#[derive(Debug, Clone, PartialEq)]
pub struct ExactSubshapeEvolution {
    /// 发生演化的源子形状引用。
    pub source: ExactSubshapeReference,
    /// 由源子形状演化得到的结果引用。
    pub results: Vec<ExactSubshapeReference>,
}

/// 特征内核输出。
#[derive(Debug, Clone)]
pub struct ExactFeatureKernelResult {
    /// 操作完成后的 B-Rep 拓扑。
    pub topology: BRepTopology,
    /// 源子形状到结果子形状的演化记录。
    pub modified: Vec<ExactSubshapeEvolution>,
    /// 操作新生成的子形状引用。
    pub generated: Vec<ExactSubshapeReference>,
    /// 操作后消失的子形状引用。
    pub deleted: Vec<ExactSubshapeReference>,
    /// 内核产生的诊断消息。
    pub diagnostics: Vec<String>,
    /// 注册表完成的实体级审计证明；直接调用内核时为空。
    pub audit: Option<ExactSolidAuditReport>,
}

/// 特征内核能力声明。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExactFeatureCapabilities {
    /// 是否支持沿边变化的半径律。
    pub variable_law: bool,
    /// 是否支持曲率连续圆角。
    pub curvature_continuity: bool,
    /// 是否沿相切边链传播选择。
    pub tangent_propagation: bool,
    /// 是否支持一次选择多个子形状。
    pub multi_selection: bool,
}

/// 精确特征执行错误。
#[derive(Debug, Clone, PartialEq)]
pub enum ExactFeatureError {
    /// 输入数据或参数无效。
    InvalidInput,
    /// 没有支持该类型的特征内核。
    UnsupportedFeature(ExactFeatureKind),
    /// 同类特征内核已注册。
    DuplicateKernel(ExactFeatureKind),
    /// 子形状选择或解析失败。
    Selection(ExactSubshapeReferenceError),
    #[doc = "特征内核执行失败。"]
    Kernel {
        #[doc = "稳定的内核错误代码。"]
        code: String,
        #[doc = "可读的内核错误说明。"]
        message: String,
    },
    /// 特征内核返回了无效拓扑。
    InvalidResultTopology,
    /// 内核结果未通过闭合、流形、定向或体积审计。
    InvalidResultSolid {
        /// 实体审计问题的稳定诊断文本。
        details: String,
    },
}

impl fmt::Display for ExactFeatureError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => formatter.write_str("精确特征输入无效"),
            Self::UnsupportedFeature(kind) => write!(formatter, "精确特征 {kind:?} 没有已注册内核"),
            Self::DuplicateKernel(kind) => write!(formatter, "精确特征 {kind:?} 内核重复注册"),
            Self::Selection(error) => write!(formatter, "精确特征选择解析失败: {error}"),
            Self::Kernel { code, message } => {
                write!(formatter, "精确特征内核失败 [{code}]: {message}")
            }
            Self::InvalidResultTopology => formatter.write_str("精确特征结果拓扑不一致"),
            Self::InvalidResultSolid { details } => {
                write!(formatter, "精确特征结果实体审计失败: {details}")
            }
        }
    }
}

/// 可独立扩展和替换的精确特征内核。
pub trait ExactFeatureKernel {
    /// 返回元素、定义或内核的语义类别。
    fn kind(&self) -> ExactFeatureKind;
    /// 查询该特征类型或内核支持的能力。
    fn capabilities(&self) -> ExactFeatureCapabilities;
    /// 返回结果实体审计使用的几何容差。
    fn validation_tolerance(&self) -> f32;
    /// 在输入拓扑上执行特征定义并返回拓扑演化结果。
    fn execute(
        &self,
        input: &BRepTopology,
        definition: &ExactFeatureDefinition,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError>;
}

/// 精确特征内核注册表与事务执行器。
pub struct ExactFeatureRegistry {
    kernels: Vec<Box<dyn ExactFeatureKernel>>,
}

impl ExactFeatureRegistry {
    /// 使用给定容差创建特征内核或空注册表。
    pub fn new() -> Self {
        Self {
            kernels: Vec::new(),
        }
    }

    /// 注册特征内核，同一类型只能注册一次。
    pub fn register(
        &mut self,
        kernel: Box<dyn ExactFeatureKernel>,
    ) -> Result<(), ExactFeatureError> {
        if self
            .kernels
            .iter()
            .any(|value| value.kind() == kernel.kind())
        {
            return Err(ExactFeatureError::DuplicateKernel(kernel.kind()));
        }
        self.kernels.push(kernel);
        Ok(())
    }

    /// 查询该特征类型或内核支持的能力。
    pub fn capabilities(&self, kind: ExactFeatureKind) -> Option<ExactFeatureCapabilities> {
        self.kernels
            .iter()
            .find(|kernel| kernel.kind() == kind)
            .map(|kernel| kernel.capabilities())
    }

    /// 在输入拓扑上执行特征定义并返回拓扑演化结果。
    pub fn execute(
        &self,
        input: &BRepTopology,
        definition: &ExactFeatureDefinition,
    ) -> Result<ExactFeatureKernelResult, ExactFeatureError> {
        if input.validate().is_err() {
            return Err(ExactFeatureError::InvalidInput);
        }
        validate_definition(definition)?;
        let kernel = self
            .kernels
            .iter()
            .find(|kernel| kernel.kind() == definition.kind())
            .ok_or(ExactFeatureError::UnsupportedFeature(definition.kind()))?;
        let mut result = kernel.execute(&input.clone(), definition)?;
        if result.topology.validate().is_err() {
            return Err(ExactFeatureError::InvalidResultTopology);
        }
        compact_exact_solid_brep(&mut result.topology).map_err(|error| {
            ExactFeatureError::InvalidResultSolid {
                details: format!("结果压实失败: {error}"),
            }
        })?;
        let audit = audit_exact_solid(
            &result.topology,
            ExactSolidAuditOptions {
                tolerance: kernel.validation_tolerance(),
                expected_solid_count: Some(input.solids.len()),
                ..ExactSolidAuditOptions::for_feature_result(&result.topology)
            },
        );
        if !audit.is_valid() {
            let topology_report = validate_exact_brep(
                &result.topology,
                ExactBRepValidationOptions {
                    parameter_tolerance: kernel.validation_tolerance(),
                    ..ExactBRepValidationOptions::default()
                },
            );
            return Err(ExactFeatureError::InvalidResultSolid {
                details: format!(
                    "实体问题={:?}; 精确拓扑问题={:?}",
                    audit.issues, topology_report.issues
                ),
            });
        }
        result.audit = Some(audit);
        Ok(result)
    }
}

impl Default for ExactFeatureRegistry {
    fn default() -> Self {
        Self::new()
    }
}

fn validate_definition(definition: &ExactFeatureDefinition) -> Result<(), ExactFeatureError> {
    let valid = match definition {
        ExactFeatureDefinition::Fillet(value) => {
            !value.edges.is_empty() && radius_valid(&value.radius)
        }
        ExactFeatureDefinition::Chamfer(value) => {
            !value.edges.is_empty()
                && match value.mode {
                    ExactChamferMode::EqualDistance(a) => positive(a),
                    ExactChamferMode::TwoDistances(a, b) => positive(a) && positive(b),
                    ExactChamferMode::DistanceAngle(distance, angle) => {
                        positive(distance)
                            && angle.is_finite()
                            && angle > 0.0
                            && angle < core::f32::consts::PI
                    }
                }
        }
        ExactFeatureDefinition::Shell(value) => positive(value.thickness),
        ExactFeatureDefinition::Draft(value) => {
            !value.faces.is_empty()
                && value.angle_radians.is_finite()
                && value.angle_radians.abs() < core::f32::consts::FRAC_PI_2
                && value.pull_direction.length() > f32::EPSILON
        }
    };
    if valid {
        Ok(())
    } else {
        Err(ExactFeatureError::InvalidInput)
    }
}

fn radius_valid(law: &ExactRadiusLaw) -> bool {
    match law {
        ExactRadiusLaw::Constant(value) => positive(*value),
        ExactRadiusLaw::Stations(values) => radius_stations_valid(values),
    }
}
fn radius_stations_valid(values: &[ExactRadiusStation]) -> bool {
    values.len() >= 2
        && values.first().is_some_and(|value| value.parameter == 0.0)
        && values.last().is_some_and(|value| value.parameter == 1.0)
        && values.iter().enumerate().all(|(index, station)| {
            station.parameter.is_finite()
                && (0.0..=1.0).contains(&station.parameter)
                && positive(station.radius)
                && (index == 0 || values[index - 1].parameter < station.parameter)
        })
}
fn positive(value: f32) -> bool {
    value.is_finite() && value > 0.0
}
