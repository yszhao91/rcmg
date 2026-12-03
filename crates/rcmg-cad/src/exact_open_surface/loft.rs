//! 多截面解析曲线驱动的开放放样曲面。

use alloc::vec::Vec;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, CurveGeometry, LoftEndCondition, SurfaceGeometry, evaluate_curve};

use super::{
    ExactOpenSurfaceResult, ExactSurfaceProfile, StripBuildRequest, add_strip, endpoints,
    finish_shell, validate,
};

/// 放样序列中的一条精确截面母线。
#[derive(Debug, Clone)]
pub struct ExactSurfaceLoftSection {
    /// 作为放样截面的解析轮廓。
    pub profile: ExactSurfaceProfile,
    /// 显式归一化参数；全部省略时使用弦长参数化。
    pub parameter: Option<f32>,
}

/// 从有序解析截面构造一张开放或周期放样曲面。
pub fn loft_open_profiles(
    sections: &[ExactSurfaceLoftSection],
    start_condition: LoftEndCondition,
    end_condition: LoftEndCondition,
    closed: bool,
    ruled: bool,
    tolerance: f32,
) -> Result<ExactOpenSurfaceResult, &'static str> {
    let minimum = if closed { 3 } else { 2 };
    if sections.len() < minimum {
        return Err("开放放样曲面的截面数量不足");
    }
    let profiles = sections
        .iter()
        .map(|item| item.profile.clone())
        .collect::<Vec<_>>();
    validate(&profiles, tolerance)?;
    let profile_closed = profiles[0].closed;
    if profiles.iter().any(|item| item.closed != profile_closed) {
        return Err("开放放样曲面的截面开闭状态不一致");
    }
    validate_conditions(start_condition, end_condition, closed, ruled)?;
    let parameters = section_parameters(sections, closed, tolerance)?;
    let starts = profiles
        .iter()
        .map(|item| endpoints(item, tolerance).map(|value| value.0))
        .collect::<Result<Vec<_>, _>>()?;
    let ends = profiles
        .iter()
        .map(|item| endpoints(item, tolerance).map(|value| value.1))
        .collect::<Result<Vec<_>, _>>()?;
    let first = &profiles[0];
    let last = profiles.last().ok_or("开放放样曲面缺少末截面")?;
    let source_name = profiles
        .iter()
        .map(|item| item.source_name.as_str())
        .collect::<Vec<_>>()
        .join("|");
    let boundary = ExactSurfaceProfile {
        source_name,
        curve: first.curve.clone(),
        parameter_range: first.parameter_range,
        closed: profile_closed,
    };
    let mut topology = BRepTopology::new();
    let mut provenance = Vec::new();
    let face = add_strip(
        &mut topology,
        StripBuildRequest {
            profile: &boundary,
            start: starts[0],
            end: ends[0],
            top_start: if closed {
                starts[0]
            } else {
                *starts.last().ok_or("放样起点缺失")?
            },
            top_end: if closed {
                ends[0]
            } else {
                *ends.last().ok_or("放样终点缺失")?
            },
            base_curve: first.curve.clone(),
            top_curve: last.curve.clone(),
            surface: SurfaceGeometry::CurveLoft {
                sections: profiles.iter().map(|item| item.curve.clone()).collect(),
                section_parameter_ranges: profiles
                    .iter()
                    .map(|item| item.parameter_range)
                    .collect(),
                section_parameters: parameters,
                start_condition,
                end_condition,
                closed,
                ruled,
            },
            start_rail_curve: CurveGeometry::LoftRail {
                section_points: starts,
                closed,
                smooth: !ruled,
            },
            end_rail_curve: CurveGeometry::LoftRail {
                section_points: ends,
                closed,
                smooth: !ruled,
            },
            surface_profile_range: (0.0, 1.0),
            sweep_range: (0.0, 1.0),
            periodic: closed,
            tolerance,
        },
        &mut provenance,
    )?;
    finish_shell(&mut topology, &boundary, face, &mut provenance);
    topology
        .validate()
        .map_err(|_| "开放放样曲面拓扑引用无效")?;
    Ok(ExactOpenSurfaceResult {
        topology,
        provenance,
    })
}

fn section_parameters(
    sections: &[ExactSurfaceLoftSection],
    closed: bool,
    tolerance: f32,
) -> Result<Vec<f32>, &'static str> {
    if sections.iter().any(|item| item.parameter.is_some()) {
        let values = sections
            .iter()
            .map(|item| {
                item.parameter
                    .ok_or("开放放样截面参数必须全部指定或全部省略")
            })
            .collect::<Result<Vec<_>, _>>()?;
        let upper = if closed {
            1.0 - tolerance
        } else {
            1.0 + tolerance
        };
        if values
            .iter()
            .any(|value| !value.is_finite() || *value < 0.0 || *value > upper)
            || values
                .windows(2)
                .any(|window| window[1] - window[0] <= tolerance)
            || (!closed
                && (values[0].abs() > tolerance
                    || (values[values.len() - 1] - 1.0).abs() > tolerance))
        {
            return Err("开放放样显式截面参数必须严格递增并覆盖参数域");
        }
        return Ok(values);
    }
    if closed {
        return Ok((0..sections.len())
            .map(|index| index as f32 / sections.len() as f32)
            .collect());
    }
    let centers = sections
        .iter()
        .map(|item| {
            let range = item.profile.parameter_range;
            evaluate_curve(&item.profile.curve, (range.0 + range.1) * 0.5)
        })
        .collect::<Vec<_>>();
    let mut values = Vec::with_capacity(centers.len());
    values.push(0.0);
    for index in 1..centers.len() {
        values.push(values[index - 1] + (centers[index] - centers[index - 1]).length());
    }
    let total = *values.last().unwrap_or(&0.0);
    if total <= tolerance {
        return Err("开放放样截面中心弦长退化");
    }
    for value in &mut values {
        *value /= total;
    }
    Ok(values)
}

fn validate_conditions(
    start: LoftEndCondition,
    end: LoftEndCondition,
    closed: bool,
    ruled: bool,
) -> Result<(), &'static str> {
    if !start.weight.is_finite()
        || start.weight <= 0.0
        || !end.weight.is_finite()
        || end.weight <= 0.0
    {
        return Err("开放放样端部权重必须为有限正数");
    }
    if (closed || ruled)
        && (!matches!(start.continuity, rcmg_topo::LoftContinuity::G0)
            || !matches!(end.continuity, rcmg_topo::LoftContinuity::G0))
    {
        return Err("周期或直纹开放放样只允许 G0 端部条件");
    }
    if !finite(start.direction) || !finite(end.direction) {
        return Err("开放放样端部方向必须为有限向量");
    }
    Ok(())
}

fn finite(value: XYZ<f32>) -> bool {
    value.x.is_finite() && value.y.is_finite() && value.z.is_finite()
}
