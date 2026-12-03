//! 配置感知的装配质量、质心与惯量汇总。

use super::model::MassProperties;
use crate::assembly::{Assembly, ComponentId, ConfigurationId};
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 装配质量属性计算选项。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MassPropertiesOptions {
    /// 指定配置；为空时使用活动配置。
    pub configuration: Option<ConfigurationId>,
    /// 是否包含参考组件。
    pub include_reference: bool,
    /// 任一组件数据缺失时是否拒绝返回部分结果。
    pub require_complete: bool,
}

impl Default for MassPropertiesOptions {
    fn default() -> Self {
        Self { configuration: None, include_reference: false, require_complete: true }
    }
}

/// 质量属性诊断类型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MassPropertiesDiagnosticCode {
    /// 请求的配置不存在。
    MissingConfiguration,
    /// 组件没有质量。
    MissingMass,
    /// 组件没有局部质心。
    MissingCenterOfMass,
    /// 组件没有局部惯量张量。
    MissingInertia,
    /// 质量属性包含非有限值或负质量。
    InvalidProperties,
    /// 无法解析组件世界变换。
    WorldTransformFailed,
}

/// 单个质量属性诊断。
#[derive(Debug, Clone)]
pub struct MassPropertiesDiagnostic {
    /// 诊断代码。
    pub code: MassPropertiesDiagnosticCode,
    /// 相关组件。
    pub component_id: Option<ComponentId>,
    /// 人类可读说明。
    pub message: String,
}

/// 装配质量属性报告。
#[derive(Debug, Clone)]
pub struct MassPropertiesReport {
    /// 完整或允许返回的部分质量属性。
    pub properties: Option<MassProperties>,
    /// 实际使用的配置。
    pub configuration: Option<ConfigurationId>,
    /// 成功参与计算的组件数量。
    pub included_components: usize,
    /// 因数据问题未参与计算的组件数量。
    pub omitted_components: usize,
    /// 所有有效物理组件是否都有完整质量属性。
    pub complete: bool,
    /// 结构化诊断。
    pub diagnostics: Vec<MassPropertiesDiagnostic>,
}

/// 计算当前装配的质量属性。
pub fn analyze_mass_properties(
    assembly: &Assembly,
    options: MassPropertiesOptions,
) -> MassPropertiesReport {
    let requested = options.configuration.or(assembly.active_configuration());
    let configuration = requested.filter(|id| assembly.get_configuration(*id).is_some());
    let mut diagnostics = Vec::new();
    if requested.is_some() && configuration.is_none() {
        diagnostics.push(MassPropertiesDiagnostic {
            code: MassPropertiesDiagnosticCode::MissingConfiguration,
            component_id: None,
            message: "质量属性请求的装配配置不存在".into(),
        });
    }

    let mut bodies = Vec::new();
    let mut omitted = 0;
    for (id, component) in assembly.components_iter() {
        if assembly.is_component_suppressed_for_configuration(*id, configuration)
            || (component.is_reference && !options.include_reference)
        {
            continue;
        }
        let Some(mass) = component.mass else {
            omitted += 1;
            diagnostics.push(diagnostic(*id, MassPropertiesDiagnosticCode::MissingMass,
                "组件缺少质量"));
            continue;
        };
        let Some(local_center) = component.center_of_mass else {
            omitted += 1;
            diagnostics.push(diagnostic(*id, MassPropertiesDiagnosticCode::MissingCenterOfMass,
                "组件缺少局部质心"));
            continue;
        };
        let Some(local_inertia) = component.inertia_tensor else {
            omitted += 1;
            diagnostics.push(diagnostic(*id, MassPropertiesDiagnosticCode::MissingInertia,
                "组件缺少局部惯量张量"));
            continue;
        };
        if !mass.is_finite() || mass < 0.0 || !finite_point(local_center)
            || local_inertia.iter().any(|value| !value.is_finite())
        {
            omitted += 1;
            diagnostics.push(diagnostic(*id, MassPropertiesDiagnosticCode::InvalidProperties,
                "组件质量属性包含非法数值"));
            continue;
        }
        let world = match assembly.get_component_world_transform(*id) {
            Ok(value) => value,
            Err(error) => {
                omitted += 1;
                diagnostics.push(diagnostic(*id, MassPropertiesDiagnosticCode::WorldTransformFailed,
                    &format!("组件世界变换失败: {error:?}")));
                continue;
            }
        };
        bodies.push(BodyProperties {
            mass,
            center: world.transform_point(local_center),
            inertia: rotate_inertia(local_inertia, world.x_axis, world.y_axis, world.z_axis),
        });
    }

    let complete = omitted == 0 && configuration == requested;
    let properties = aggregate(&bodies);
    MassPropertiesReport {
        properties: if options.require_complete && !complete { None } else { properties },
        configuration,
        included_components: bodies.len(),
        omitted_components: omitted,
        complete,
        diagnostics,
    }
}

struct BodyProperties {
    mass: f32,
    center: XYZ<f32>,
    inertia: [f32; 9],
}

fn aggregate(bodies: &[BodyProperties]) -> Option<MassProperties> {
    let total_mass = bodies.iter().map(|body| body.mass).sum::<f32>();
    if !total_mass.is_finite() || total_mass <= 0.0 {
        return None;
    }
    let weighted_center = bodies.iter().fold(XYZ::ZERO, |sum, body| {
        sum + body.center * body.mass
    });
    let center_of_mass = weighted_center / total_mass;
    let mut inertia = [0.0; 9];
    for body in bodies {
        add_matrix(&mut inertia, &body.inertia);
        let offset = body.center - center_of_mass;
        add_parallel_axis(&mut inertia, body.mass, offset);
    }
    Some(MassProperties { total_mass, center_of_mass, inertia_tensor: inertia })
}

fn rotate_inertia(inertia: [f32; 9], x: XYZ<f32>, y: XYZ<f32>, z: XYZ<f32>) -> [f32; 9] {
    let rotation = [[x.x, y.x, z.x], [x.y, y.y, z.y], [x.z, y.z, z.z]];
    let mut result = [0.0; 9];
    for row in 0..3 {
        for column in 0..3 {
            for i in 0..3 {
                for j in 0..3 {
                    result[row * 3 + column] += rotation[row][i] * inertia[i * 3 + j]
                        * rotation[column][j];
                }
            }
        }
    }
    result
}

fn add_parallel_axis(inertia: &mut [f32; 9], mass: f32, offset: XYZ<f32>) {
    let squared = offset.dot(offset);
    let values = [offset.x, offset.y, offset.z];
    for row in 0..3 {
        for column in 0..3 {
            let identity = if row == column { 1.0 } else { 0.0 };
            inertia[row * 3 + column] += mass
                * (squared * identity - values[row] * values[column]);
        }
    }
}

fn add_matrix(target: &mut [f32; 9], value: &[f32; 9]) {
    for (target, value) in target.iter_mut().zip(value) { *target += *value; }
}

fn finite_point(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}

fn diagnostic(id: ComponentId, code: MassPropertiesDiagnosticCode, message: &str)
    -> MassPropertiesDiagnostic {
    MassPropertiesDiagnostic { code, component_id: Some(id), message: message.into() }
}
