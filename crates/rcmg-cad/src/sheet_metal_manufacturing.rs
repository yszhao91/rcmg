//! 钣金展开结果的制造折弯表与角部工艺记录。

extern crate alloc;

use alloc::{collections::{BTreeMap, BTreeSet}, string::String, vec::Vec};
use core::fmt;

use crate::sheet_metal::SheetMetalRule;
use crate::sheet_metal_corner_closure::CornerClosureKind;
use crate::sheet_metal_multi_edge_flat_pattern::FlatPatternCornerRecord;
use crate::sheet_metal_unfold::SheetMetalFlatPattern;

/// 相对于展开面法向观察时的压弯方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ManufacturingBendDirection {
    #[doc = "相对平整图正法向向上折弯。"] Up,
    #[doc = "相对平整图正法向向下折弯。"] Down,
}

/// 一条不绑定具体机床的权威折弯表记录。
#[derive(Debug, Clone, PartialEq)]
pub struct ManufacturingBendRecord {
    /// 确定性候选顺序；实际机床排序可在工艺规划层覆盖。
    pub sequence: usize,
    #[doc = "折弯连接的稳定标识。"] pub bend_id: String,
    #[doc = "固定侧父面板的稳定标识。"] pub parent_panel: String,
    #[doc = "移动侧子面板的稳定标识。"] pub child_panel: String,
    /// 若父面板本身由折弯形成，则该折弯是当前折弯的拓扑前置项。
    pub prerequisite_bend_id: Option<String>,
    #[doc = "制造视角下的折弯方向。"] pub direction: ManufacturingBendDirection,
    #[doc = "从平整状态到成形状态的有符号折叠角。"] pub fold_angle_radians: f32,
    #[doc = "成形后两面之间的夹角。"] pub included_angle_radians: f32,
    #[doc = "平整图中折弯线的起点。"] pub line_start: [f32; 2],
    #[doc = "平整图中折弯线的终点。"] pub line_end: [f32; 2],
    #[doc = "折弯线的实际长度。"] pub line_length: f32,
    #[doc = "折弯内侧半径。"] pub inside_radius: f32,
    #[doc = "折弯中性层半径。"] pub neutral_radius: f32,
    #[doc = "中性层上的折弯展开长度。"] pub bend_allowance: f32,
    #[doc = "折弯外侧退距。"] pub outside_setback: f32,
    #[doc = "用于毛坯扣减的折弯扣除量。"] pub bend_deduction: f32,
}

/// 一条角缝的制造检查记录。
#[derive(Debug, Clone, PartialEq)]
pub struct ManufacturingCornerRecord {
    #[doc = "角部记录的稳定标识。"] pub corner_id: String,
    #[doc = "进入角部的法兰边标识。"] pub incoming_edge: String,
    #[doc = "离开角部的法兰边标识。"] pub outgoing_edge: String,
    #[doc = "角部接缝的材料布置方式。"] pub kind: CornerClosureKind,
    #[doc = "两片保留材料之间的名义净间隙。"] pub nominal_clearance: f32,
    #[doc = "搭接接缝的实际搭接长度。"] pub overlap_length: f32,
}

/// 与具体导出格式、UI 和机床解耦的制造报告。
#[derive(Debug, Clone, PartialEq)]
pub struct SheetMetalManufacturingReport {
    #[doc = "展开树根面板的稳定标识。"] pub root_panel: String,
    #[doc = "报告适用的统一板厚。"] pub thickness: f32,
    #[doc = "报告使用的中性层 K 因子。"] pub k_factor: f32,
    #[doc = "按制造顺序排列的折弯记录。"] pub bends: Vec<ManufacturingBendRecord>,
    #[doc = "需要制造处理的角部接缝记录。"] pub corners: Vec<ManufacturingCornerRecord>,
}

/// 钣金制造报告生成失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SheetMetalManufacturingError {
    #[doc = "验收容差不是有限正数。"] InvalidTolerance,
    #[doc = "钣金规则未通过有效性校验。"] InvalidRule,
    #[doc = "平整图结构或数值无效。"] InvalidPattern,
    #[doc = "存在重复的折弯标识。"] DuplicateBend,
    #[doc = "非根折弯缺少可追溯的父级折弯。"] MissingParentBend,
    #[doc = "折弯展开量与钣金规则计算结果不一致。"] InconsistentAllowance,
    #[doc = "角部记录引用无效或数值不一致。"] InvalidCorner,
}

impl fmt::Display for SheetMetalManufacturingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTolerance => "制造报告容差无效",
            Self::InvalidRule => "制造报告钣金规则无效",
            Self::InvalidPattern => "制造报告展开数据无效",
            Self::DuplicateBend => "制造报告折弯 ID 重复",
            Self::MissingParentBend => "面板声明了无法解析的父折弯",
            Self::InconsistentAllowance => "展开折弯余量与钣金规则不一致",
            Self::InvalidCorner => "制造报告角部记录无效或重复",
        })
    }
}

impl std::error::Error for SheetMetalManufacturingError {}

/// 从完整展开图生成可供 UI、命令行和导出器共同使用的制造报告。
pub fn build_sheet_metal_manufacturing_report(
    pattern: &SheetMetalFlatPattern,
    corner_records: &[FlatPatternCornerRecord],
    rule: SheetMetalRule,
    tolerance: f32,
) -> Result<SheetMetalManufacturingReport, SheetMetalManufacturingError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(SheetMetalManufacturingError::InvalidTolerance);
    }
    rule.validate().map_err(|_| SheetMetalManufacturingError::InvalidRule)?;
    if pattern.root_panel.is_empty() || pattern.panels.is_empty()
        || pattern.panels.iter().all(|panel| panel.id != pattern.root_panel)
    {
        return Err(SheetMetalManufacturingError::InvalidPattern);
    }
    let child_to_bend = validate_bends(pattern)?;
    let ordered = dependency_order(pattern, &child_to_bend)?;
    let mut bends = Vec::with_capacity(ordered.len());
    for (sequence, index) in ordered.into_iter().enumerate() {
        let bend = &pattern.bends[index];
        let angle = bend.fold_angle_radians.abs();
        let neutral_radius = bend.inside_radius + rule.k_factor * rule.thickness;
        let expected_allowance = neutral_radius * angle;
        let allowed = tolerance.max(expected_allowance.abs() * 1.0e-4);
        if (bend.bend_allowance - expected_allowance).abs() > allowed {
            return Err(SheetMetalManufacturingError::InconsistentAllowance);
        }
        let outside_setback = (bend.inside_radius + rule.thickness) * (angle * 0.5).tan();
        let delta = [
            bend.line_end[0] - bend.line_start[0],
            bend.line_end[1] - bend.line_start[1],
        ];
        bends.push(ManufacturingBendRecord {
            sequence: sequence + 1,
            bend_id: bend.id.clone(),
            parent_panel: bend.parent_panel.clone(),
            child_panel: bend.child_panel.clone(),
            prerequisite_bend_id: child_to_bend.get(bend.parent_panel.as_str())
                .map(|value| pattern.bends[*value].id.clone()),
            direction: if bend.fold_angle_radians.is_sign_positive() {
                ManufacturingBendDirection::Up
            } else {
                ManufacturingBendDirection::Down
            },
            fold_angle_radians: bend.fold_angle_radians,
            included_angle_radians: core::f32::consts::PI - angle,
            line_start: bend.line_start,
            line_end: bend.line_end,
            line_length: (delta[0] * delta[0] + delta[1] * delta[1]).sqrt(),
            inside_radius: bend.inside_radius,
            neutral_radius,
            bend_allowance: bend.bend_allowance,
            outside_setback,
            bend_deduction: 2.0 * outside_setback - bend.bend_allowance,
        });
    }
    let corners = validate_corners(corner_records)?;
    Ok(SheetMetalManufacturingReport {
        root_panel: pattern.root_panel.clone(),
        thickness: rule.thickness,
        k_factor: rule.k_factor,
        bends,
        corners,
    })
}

fn validate_bends(
    pattern: &SheetMetalFlatPattern,
) -> Result<BTreeMap<&str, usize>, SheetMetalManufacturingError> {
    let panel_ids = pattern.panels.iter().map(|panel| panel.id.as_str()).collect::<BTreeSet<_>>();
    let mut bend_ids = BTreeSet::new();
    let mut child_to_bend = BTreeMap::new();
    for (index, bend) in pattern.bends.iter().enumerate() {
        if bend.id.is_empty() || !bend_ids.insert(bend.id.as_str()) {
            return Err(SheetMetalManufacturingError::DuplicateBend);
        }
        if !panel_ids.contains(bend.parent_panel.as_str())
            || !panel_ids.contains(bend.child_panel.as_str())
            || child_to_bend.insert(bend.child_panel.as_str(), index).is_some()
            || !bend.fold_angle_radians.is_finite()
            || bend.fold_angle_radians.abs() <= 1.0e-6
            || !bend.bend_allowance.is_finite()
            || bend.bend_allowance < 0.0
        {
            return Err(SheetMetalManufacturingError::InvalidPattern);
        }
    }
    Ok(child_to_bend)
}

fn dependency_order(
    pattern: &SheetMetalFlatPattern,
    child_to_bend: &BTreeMap<&str, usize>,
) -> Result<Vec<usize>, SheetMetalManufacturingError> {
    let mut depth_cache = BTreeMap::<usize, usize>::new();
    let mut values = (0..pattern.bends.len()).map(|index| {
        bend_depth(index, pattern, child_to_bend, &mut depth_cache, &mut BTreeSet::new())
            .map(|depth| (depth, pattern.bends[index].id.as_str(), index))
    }).collect::<Result<Vec<_>, _>>()?;
    values.sort_by(|left, right| left.0.cmp(&right.0).then_with(|| left.1.cmp(right.1)));
    Ok(values.into_iter().map(|value| value.2).collect())
}

fn bend_depth(
    index: usize,
    pattern: &SheetMetalFlatPattern,
    child_to_bend: &BTreeMap<&str, usize>,
    cache: &mut BTreeMap<usize, usize>,
    visiting: &mut BTreeSet<usize>,
) -> Result<usize, SheetMetalManufacturingError> {
    if let Some(value) = cache.get(&index) { return Ok(*value); }
    if !visiting.insert(index) { return Err(SheetMetalManufacturingError::InvalidPattern); }
    let bend = &pattern.bends[index];
    let depth = if bend.parent_panel == pattern.root_panel {
        0
    } else {
        let parent = child_to_bend.get(bend.parent_panel.as_str())
            .ok_or(SheetMetalManufacturingError::MissingParentBend)?;
        bend_depth(*parent, pattern, child_to_bend, cache, visiting)? + 1
    };
    visiting.remove(&index);
    cache.insert(index, depth);
    Ok(depth)
}

fn validate_corners(
    records: &[FlatPatternCornerRecord],
) -> Result<Vec<ManufacturingCornerRecord>, SheetMetalManufacturingError> {
    let mut ids = BTreeSet::new();
    records.iter().map(|record| {
        if record.id.is_empty() || record.incoming_edge.is_empty() || record.outgoing_edge.is_empty()
            || record.incoming_edge == record.outgoing_edge || !ids.insert(record.id.as_str())
            || !record.layout.nominal_clearance.is_finite()
            || record.layout.nominal_clearance < 0.0
            || !record.layout.overlap_length.is_finite()
            || record.layout.overlap_length < 0.0
        {
            return Err(SheetMetalManufacturingError::InvalidCorner);
        }
        Ok(ManufacturingCornerRecord {
            corner_id: record.id.clone(),
            incoming_edge: record.incoming_edge.clone(),
            outgoing_edge: record.outgoing_edge.clone(),
            kind: record.kind,
            nominal_clearance: record.layout.nominal_clearance,
            overlap_length: record.layout.overlap_length,
        })
    }).collect()
}
