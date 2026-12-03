//! 非破坏式、配置感知的装配爆炸图生成。

use super::model::{ExplodeStep, ExplodedView};
use crate::assembly::{
    Assembly, AssemblyError, AssemblyResult, ComponentId, ConfigurationId,
};
use alloc::collections::BTreeMap;
use alloc::vec::Vec;
use rcmg_core::XYZ;

/// 爆炸方向策略。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ExplodeDirection {
    /// 每个组件沿装配中心指向组件原点的径向移动。
    Radial {
        /// 位于中心的组件使用该后备方向。
        fallback: XYZ<f32>,
    },
    /// 所有组件沿统一世界方向分层移动。
    Axis {
        /// 世界空间方向。
        direction: XYZ<f32>,
    },
}

/// 爆炸图生成选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ExplodedViewOptions {
    /// 指定配置；为空时使用活动配置。
    pub configuration: Option<ConfigurationId>,
    /// 相邻爆炸步骤的世界空间距离。
    pub spacing: f32,
    /// 爆炸方向策略。
    pub direction: ExplodeDirection,
    /// 是否包含固定组件。
    pub include_fixed: bool,
    /// 是否包含参考组件。
    pub include_reference: bool,
}

impl Default for ExplodedViewOptions {
    fn default() -> Self {
        Self {
            configuration: None,
            spacing: 25.0,
            direction: ExplodeDirection::Radial { fallback: XYZ::new(1.0, 0.0, 0.0) },
            include_fixed: false,
            include_reference: false,
        }
    }
}

/// 爆炸图生成报告。
#[derive(Debug, Clone)]
pub struct ExplodedViewReport {
    /// 非破坏式爆炸步骤。
    pub view: ExplodedView,
    /// 实际使用的配置。
    pub configuration: Option<ConfigurationId>,
    /// 被配置、参考或固定策略排除的组件数量。
    pub excluded_components: usize,
}

impl ExplodedView {
    /// 生成非破坏式爆炸图。
    pub fn generate(
        assembly: &Assembly,
        options: ExplodedViewOptions,
    ) -> AssemblyResult<ExplodedViewReport> {
        validate_options(options)?;
        let requested = options.configuration.or(assembly.active_configuration());
        let configuration = match requested {
            Some(id) if assembly.get_configuration(id).is_none() => {
                return Err(AssemblyError::ConfigurationError(
                    alloc::format!("爆炸图配置不存在: {id:?}"),
                ));
            }
            value => value,
        };

        let mut components = Vec::new();
        let mut excluded_components = 0;
        for (id, component) in assembly.components_iter() {
            if assembly.is_component_suppressed_for_configuration(*id, configuration)
                || (!options.include_fixed && component.is_fixed)
                || (!options.include_reference && component.is_reference)
            {
                excluded_components += 1;
                continue;
            }
            let world = assembly.get_component_world_transform(*id)?;
            components.push((*id, world.origin));
        }
        components.sort_unstable_by_key(|entry| entry.0);
        let center = if components.is_empty() {
            XYZ::ZERO
        } else {
            components.iter().fold(XYZ::ZERO, |sum, entry| sum + entry.1)
                / components.len() as f32
        };

        let mut ordered = components
            .into_iter()
            .map(|(id, origin)| (id, origin, direction_for(options.direction, origin, center)))
            .collect::<Vec<_>>();
        if let ExplodeDirection::Axis { direction } = options.direction {
            let direction = direction.normalize();
            ordered.sort_unstable_by(|left, right| {
                left.1.dot(direction).total_cmp(&right.1.dot(direction))
                    .then_with(|| left.0.cmp(&right.0))
            });
        }
        let steps = ordered
            .into_iter()
            .enumerate()
            .map(|(index, (component, _, direction))| ExplodeStep {
                component,
                direction,
                distance: options.spacing * (index + 1) as f32,
            })
            .collect();
        Ok(ExplodedViewReport {
            view: ExplodedView { steps },
            configuration,
            excluded_components,
        })
    }

    /// 返回每个组件需要在世界空间叠加的预览偏移。
    pub fn world_offsets(&self) -> BTreeMap<ComponentId, XYZ<f32>> {
        self.steps.iter().map(|step| {
            (step.component, step.direction * step.distance)
        }).collect()
    }
}

fn validate_options(options: ExplodedViewOptions) -> AssemblyResult<()> {
    if !options.spacing.is_finite() || options.spacing < 0.0 {
        return Err(AssemblyError::Other("爆炸图间距必须是有限非负数".into()));
    }
    let direction = match options.direction {
        ExplodeDirection::Radial { fallback } => fallback,
        ExplodeDirection::Axis { direction } => direction,
    };
    if !finite(direction) || direction.length() <= f32::EPSILON {
        return Err(AssemblyError::Other("爆炸图方向必须是有限非零向量".into()));
    }
    Ok(())
}

fn direction_for(mode: ExplodeDirection, origin: XYZ<f32>, center: XYZ<f32>) -> XYZ<f32> {
    match mode {
        ExplodeDirection::Axis { direction } => direction.normalize(),
        ExplodeDirection::Radial { fallback } => {
            let radial = origin - center;
            if radial.length() <= f32::EPSILON { fallback.normalize() } else { radial.normalize() }
        }
    }
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
