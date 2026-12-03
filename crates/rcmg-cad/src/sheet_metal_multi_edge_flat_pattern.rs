//! 多边边线法兰的面板图、折弯连接和角部制造轮廓。

extern crate alloc;

use alloc::{collections::BTreeMap, format, string::String, vec, vec::Vec};
use core::fmt;

use rcmg_core::XYZ;

use crate::sheet_metal_corner_closure::{
    CornerClosureDefinition, CornerClosureInput, CornerClosureKind, CornerClosureLayout,
    CornerTrimPlane, calculate_corner_closure,
};
use crate::sheet_metal_edge_chain::OrderedSheetMetalEdgeChain;
use crate::sheet_metal_edge_flange::EdgeFlangeLayout;
use crate::sheet_metal_unfold::{SheetMetalBendConnection, SheetMetalPanel};

/// 一条稳定边及其已求值法兰布局。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiEdgeFlangeFlatInput {
    #[doc = "对应有序边链中源边的稳定标识。"] pub edge_id: String,
    #[doc = "该边法兰的权威成形布局。"] pub layout: EdgeFlangeLayout,
    /// 释放槽处理后仍可作为有效折弯线的轴向范围。
    pub retained_axis_range: [f32; 2],
}

/// 展开图中保留的角部制造语义。
#[derive(Debug, Clone, PartialEq)]
pub struct FlatPatternCornerRecord {
    #[doc = "平整图角部记录的稳定标识。"] pub id: String,
    #[doc = "进入该角部的源边标识。"] pub incoming_edge: String,
    #[doc = "离开该角部的源边标识。"] pub outgoing_edge: String,
    #[doc = "角部接缝的材料布置方式。"] pub kind: CornerClosureKind,
    #[doc = "该角部对应的三维闭合布局。"] pub layout: CornerClosureLayout,
}

/// 可直接并入完整钣金展开树的多边法兰子图。
#[derive(Debug, Clone, PartialEq)]
pub struct MultiEdgeFlangeFlatGraph {
    #[doc = "参与展开的基板与法兰面板。"] pub panels: Vec<SheetMetalPanel>,
    #[doc = "连接面板的折弯关系。"] pub bends: Vec<SheetMetalBendConnection>,
    #[doc = "相邻法兰之间的角部记录。"] pub corners: Vec<FlatPatternCornerRecord>,
}

/// 多边法兰平整图关系图构造失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiEdgeFlangeFlatError {
    #[doc = "输入链、基板边界或局部坐标系无效。"] InvalidInput,
    #[doc = "同一源边提供了多个法兰输入。"] DuplicateEdge,
    #[doc = "有序边链中的边缺少法兰输入。"] MissingEdge,
    #[doc = "相邻法兰无法形成有效角部方向。"] DegenerateCorner,
    #[doc = "角部闭合布局计算失败。"] CornerLayout,
    #[doc = "分割后存在没有有效边界的面板。"] EmptyPanel,
}

impl fmt::Display for MultiEdgeFlangeFlatError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "多边法兰展开输入无效",
            Self::DuplicateEdge => "多边法兰展开存在重复稳定边",
            Self::MissingEdge => "边链缺少对应法兰布局",
            Self::DegenerateCorner => "相邻法兰不能形成有效角缝",
            Self::CornerLayout => "多边法兰角部制造布局失败",
            Self::EmptyPanel => "角部裁切完全移除了法兰面板",
        })
    }
}

impl std::error::Error for MultiEdgeFlangeFlatError {}

/// 构造以同一基板为父节点的多法兰展开子图。
#[allow(clippy::too_many_arguments)]
pub fn build_multi_edge_flange_flat_graph(
    parent_panel: &str,
    chains: &[OrderedSheetMetalEdgeChain],
    inputs: &[MultiEdgeFlangeFlatInput],
    kind: CornerClosureKind,
    gap: f32,
    overlap_ratio: f32,
    thickness: f32,
    tolerance: f32,
) -> Result<MultiEdgeFlangeFlatGraph, MultiEdgeFlangeFlatError> {
    validate(parent_panel, chains, inputs, gap, overlap_ratio, thickness, tolerance)?;
    let layouts = inputs.iter().map(|item| (item.edge_id.as_str(), item.layout))
        .collect::<BTreeMap<_, _>>();
    let mut trims = BTreeMap::<&str, Vec<CornerTrimPlane>>::new();
    let mut extensions = BTreeMap::<&str, [f32; 2]>::new();
    let mut corners = Vec::new();
    for (chain_index, chain) in chains.iter().enumerate() {
        for (corner_index, corner) in chain.corners.iter().enumerate() {
            let incoming = &chain.edges[corner.incoming_edge];
            let outgoing = &chain.edges[corner.outgoing_edge];
            let first = *layouts.get(incoming.id.as_str())
                .ok_or(MultiEdgeFlangeFlatError::MissingEdge)?;
            let second = *layouts.get(outgoing.id.as_str())
                .ok_or(MultiEdgeFlangeFlatError::MissingEdge)?;
            let layout = corner_layout(
                first, second, corner.point,
                unit(incoming.start - incoming.end).ok_or(MultiEdgeFlangeFlatError::DegenerateCorner)?,
                unit(outgoing.end - outgoing.start).ok_or(MultiEdgeFlangeFlatError::DegenerateCorner)?,
                kind, gap, overlap_ratio, thickness,
            )?;
            trims.entry(incoming.id.as_str()).or_default().push(layout.first_trim);
            trims.entry(outgoing.id.as_str()).or_default().push(layout.second_trim);
            if kind == CornerClosureKind::FirstOverlap && layout.overlap_length > tolerance {
                extend_at_corner(&mut extensions, incoming.id.as_str(), first, corner.point, layout.overlap_length);
            }
            if kind == CornerClosureKind::SecondOverlap && layout.overlap_length > tolerance {
                extend_at_corner(&mut extensions, outgoing.id.as_str(), second, corner.point, layout.overlap_length);
            }
            corners.push(FlatPatternCornerRecord {
                id: format!("corner/{chain_index}/{corner_index}"),
                incoming_edge: incoming.id.clone(), outgoing_edge: outgoing.id.clone(),
                kind, layout,
            });
        }
    }

    let mut panels = Vec::with_capacity(inputs.len());
    let mut bends = Vec::with_capacity(inputs.len());
    for input in inputs {
        let extension = extensions.get(input.edge_id.as_str()).copied().unwrap_or([0.0; 2]);
        let mut boundary = panel_boundary(input.layout, extension);
        if let Some(planes) = trims.get(input.edge_id.as_str()) {
            for plane in planes {
                boundary = clip_polygon(&boundary, *plane, tolerance);
            }
        }
        if boundary.len() < 3 {
            return Err(MultiEdgeFlangeFlatError::EmptyPanel);
        }
        let panel_id = format!("flange/{}", input.edge_id);
        panels.push(SheetMetalPanel { id: panel_id.clone(), loops: vec![boundary] });
        bends.push(bend_connection(parent_panel, &panel_id, input));
    }
    Ok(MultiEdgeFlangeFlatGraph { panels, bends, corners })
}

#[allow(clippy::too_many_arguments)]
fn corner_layout(
    first: EdgeFlangeLayout,
    second: EdgeFlangeLayout,
    hint: XYZ<f32>,
    first_interior: XYZ<f32>,
    second_interior: XYZ<f32>,
    kind: CornerClosureKind,
    gap: f32,
    overlap_ratio: f32,
    thickness: f32,
) -> Result<CornerClosureLayout, MultiEdgeFlangeFlatError> {
    let seam = unit(first.flange_normal.cross(second.flange_normal))
        .ok_or(MultiEdgeFlangeFlatError::DegenerateCorner)?;
    let line = plane_line(
        first.neutral_tangent_end, first.flange_normal,
        second.neutral_tangent_end, second.flange_normal,
    )?;
    let corner = line + seam * (hint - line).dot(seam);
    calculate_corner_closure(CornerClosureInput {
        corner, first_plane_normal: first.flange_normal,
        second_plane_normal: second.flange_normal,
        first_interior_direction: first_interior,
        second_interior_direction: second_interior,
        first_thickness: thickness, second_thickness: thickness,
    }, CornerClosureDefinition { kind, gap, overlap_ratio })
        .map_err(|_| MultiEdgeFlangeFlatError::CornerLayout)
}

fn panel_boundary(layout: EdgeFlangeLayout, extension: [f32; 2]) -> Vec<XYZ<f32>> {
    let width = (layout.axis_end - layout.axis_start).length();
    let tangent_start = layout.neutral_tangent_end - layout.axis_direction * extension[0];
    let tangent_end = layout.neutral_tangent_end + layout.axis_direction * (width + extension[1]);
    let free_start = layout.free_edge_start - layout.axis_direction * extension[0];
    let free_end = layout.free_edge_end + layout.axis_direction * extension[1];
    vec![tangent_start, tangent_end, free_end, free_start]
}

fn bend_connection(
    parent_panel: &str,
    child_panel: &str,
    input: &MultiEdgeFlangeFlatInput,
) -> SheetMetalBendConnection {
    let layout = input.layout;
    let retained_start = input.retained_axis_range[0];
    let retained_end = input.retained_axis_range[1];
    let angle = layout.flat_pattern.angle_radians;
    SheetMetalBendConnection {
        id: format!("bend/{}", input.edge_id),
        parent_panel: parent_panel.into(), child_panel: child_panel.into(),
        axis_start: layout.neutral_center_start + layout.axis_direction * retained_start,
        axis_end: layout.neutral_center_start + layout.axis_direction * retained_end,
        parent_tangent_start: layout.neutral_tangent_start + layout.axis_direction * retained_start,
        parent_tangent_end: layout.neutral_tangent_start + layout.axis_direction * retained_end,
        fold_angle_radians: angle,
        flat_direction: rotate(layout.flange_direction, layout.axis_direction, -angle),
        bend_allowance: layout.bend_allowance,
        inside_radius: layout.flat_pattern.inside_radius,
    }
}

fn extend_at_corner<'a>(
    extensions: &mut BTreeMap<&'a str, [f32; 2]>,
    id: &'a str,
    layout: EdgeFlangeLayout,
    corner: XYZ<f32>,
    overlap: f32,
) {
    let values = extensions.entry(id).or_insert([0.0; 2]);
    let start_distance = (corner - layout.axis_start).length();
    let end_distance = (corner - layout.axis_end).length();
    if start_distance <= end_distance {
        values[0] = values[0].max(start_distance + overlap);
    } else {
        values[1] = values[1].max(end_distance + overlap);
    }
}

fn clip_polygon(points: &[XYZ<f32>], plane: CornerTrimPlane, tolerance: f32) -> Vec<XYZ<f32>> {
    if points.is_empty() { return Vec::new(); }
    let mut result = Vec::new();
    for index in 0..points.len() {
        let current = points[index];
        let next = points[(index + 1) % points.len()];
        let current_distance = (current - plane.origin).dot(plane.inward_normal);
        let next_distance = (next - plane.origin).dot(plane.inward_normal);
        let current_inside = current_distance >= -tolerance;
        let next_inside = next_distance >= -tolerance;
        if current_inside { result.push(current); }
        if current_inside != next_inside {
            let denominator = current_distance - next_distance;
            if denominator.abs() > tolerance {
                result.push(current + (next - current) * (current_distance / denominator));
            }
        }
    }
    result
}

fn validate(
    parent: &str,
    chains: &[OrderedSheetMetalEdgeChain],
    inputs: &[MultiEdgeFlangeFlatInput],
    gap: f32,
    overlap: f32,
    thickness: f32,
    tolerance: f32,
) -> Result<(), MultiEdgeFlangeFlatError> {
    if parent.is_empty() || chains.is_empty() || inputs.is_empty()
        || !gap.is_finite() || gap < 0.0 || !overlap.is_finite() || overlap < 0.0
        || !thickness.is_finite() || thickness <= 0.0
        || !tolerance.is_finite() || tolerance <= 0.0
    {
        return Err(MultiEdgeFlangeFlatError::InvalidInput);
    }
    let mut ids = BTreeMap::new();
    for input in inputs {
        let retained = input.retained_axis_range;
        let width = (input.layout.axis_end - input.layout.axis_start).length();
        if input.edge_id.is_empty() || ids.insert(input.edge_id.as_str(), ()).is_some()
            || !retained[0].is_finite() || !retained[1].is_finite()
            || retained[0] < 0.0 || retained[1] <= retained[0]
            || retained[1] > width + tolerance
        {
            return Err(MultiEdgeFlangeFlatError::DuplicateEdge);
        }
    }
    if chains.iter().flat_map(|chain| &chain.edges)
        .any(|edge| !ids.contains_key(edge.id.as_str()))
    {
        return Err(MultiEdgeFlangeFlatError::MissingEdge);
    }
    Ok(())
}

fn plane_line(
    a: XYZ<f32>, an: XYZ<f32>, b: XYZ<f32>, bn: XYZ<f32>,
) -> Result<XYZ<f32>, MultiEdgeFlangeFlatError> {
    let cross = an.cross(bn);
    let denominator = cross.dot(cross);
    if denominator <= 1.0e-12 { return Err(MultiEdgeFlangeFlatError::DegenerateCorner); }
    Ok((bn.cross(cross) * an.dot(a) + cross.cross(an) * bn.dot(b)) / denominator)
}

fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > 1.0e-8).then(|| value / length)
}

fn rotate(value: XYZ<f32>, axis: XYZ<f32>, angle: f32) -> XYZ<f32> {
    let cosine = angle.cos();
    let sine = angle.sin();
    value * cosine + axis.cross(value) * sine + axis * axis.dot(value) * (1.0 - cosine)
}
