//! 独立边线法兰体的多边链转角延伸与精确裁切编排。

extern crate alloc;

use alloc::{format, string::String, vec::Vec};
use core::fmt;

use rcmg_core::XYZ;
use rcmg_topo::{BRepTopology, FaceId, PCurveDomainOptions};

use crate::sheet_metal::SheetMetalRule;
use crate::sheet_metal_corner_closure::{
    CornerClosureDefinition, CornerClosureInput, CornerClosureKind, CornerClosureLayout,
    calculate_corner_closure,
};
use crate::sheet_metal_corner_extension_brep::extend_sheet_metal_flange_corner;
use crate::sheet_metal_corner_trim_brep::apply_corner_closure_brep;
use crate::sheet_metal_edge_chain::OrderedSheetMetalEdgeChain;
use crate::sheet_metal_edge_flange::EdgeFlangeLayout;

/// 尚未连接到基板、但已包含解析折弯区的单边法兰体。
#[derive(Debug, Clone)]
pub struct IndependentEdgeFlangeBRep {
    #[doc = "对应源边的稳定标识。"]
    pub edge_id: String,
    #[doc = "该边独立构造的法兰拓扑。"]
    pub topology: BRepTopology,
    #[doc = "法兰连接基板的端面。"]
    pub base_connection_face: FaceId,
    #[doc = "用于角部求交的法兰主宽面。"]
    pub flange_broad_face: FaceId,
    #[doc = "生成该法兰所用的权威几何布局。"]
    pub layout: EdgeFlangeLayout,
}

/// 多边链完成全部角部处理后的独立法兰集合。
#[derive(Debug, Clone)]
pub struct MultiEdgeFlangeCornerResult {
    #[doc = "完成角部闭合后的各独立法兰结果。"]
    pub flanges: Vec<IndependentEdgeFlangeBRep>,
    #[doc = "按相邻法兰对排列的角部闭合布局。"]
    pub corner_layouts: Vec<CornerClosureLayout>,
}

/// 多边法兰角部闭合失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MultiEdgeFlangeCornerError {
    #[doc = "输入链、法兰集合或容差无效。"]
    InvalidInput,
    #[doc = "链中的边没有对应法兰结果。"]
    MissingFlange,
    #[doc = "同一源边提供了多个法兰结果。"]
    DuplicateFlange,
    #[doc = "无法从法兰面提取角部计算所需的平面信息。"]
    FaceProbe,
    #[doc = "相邻法兰平行，无法形成唯一角缝。"]
    ParallelFlanges,
    #[doc = "角部闭合布局计算失败。"]
    ClosureLayout,
    #[doc = "法兰角部精确延伸失败。"]
    Extension,
    #[doc = "法兰角部精确修剪失败。"]
    Trim,
    #[doc = "角部处理后丢失基板连接面。"]
    LostBaseConnection,
    #[doc = "角部处理后丢失法兰主宽面。"]
    LostBroadFace,
}

impl fmt::Display for MultiEdgeFlangeCornerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidInput => "多边法兰转角输入无效",
            Self::MissingFlange => "多边链缺少对应的独立法兰体",
            Self::DuplicateFlange => "多边链存在重复的独立法兰体",
            Self::FaceProbe => "多边法兰宽面无法建立解析探针",
            Self::ParallelFlanges => "相邻法兰平行，不能形成唯一角缝",
            Self::ClosureLayout => "多边法兰转角制造布局失败",
            Self::Extension => "多边法兰搭接材料延伸失败",
            Self::Trim => "多边法兰独立角部裁切失败",
            Self::LostBaseConnection => "角部处理后丢失基板连接面",
            Self::LostBroadFace => "角部处理后丢失法兰宽面",
        })
    }
}

impl std::error::Error for MultiEdgeFlangeCornerError {}

/// 按已规范化边链依次处理开放、对接、斜接和双向搭接角部。
pub fn process_multi_edge_flange_corners(
    chain: &OrderedSheetMetalEdgeChain,
    mut flanges: Vec<IndependentEdgeFlangeBRep>,
    kind: CornerClosureKind,
    gap: f32,
    overlap_ratio: f32,
    rule: SheetMetalRule,
    tolerance: f32,
) -> Result<MultiEdgeFlangeCornerResult, MultiEdgeFlangeCornerError> {
    validate(chain, &flanges, gap, overlap_ratio, rule, tolerance)?;
    let mut layouts = Vec::with_capacity(chain.corners.len());
    for corner in &chain.corners {
        let incoming_id = &chain.edges[corner.incoming_edge].id;
        let outgoing_id = &chain.edges[corner.outgoing_edge].id;
        let first_index = flange_index(&flanges, incoming_id)?;
        let second_index = flange_index(&flanges, outgoing_id)?;
        let first_direction =
            unit(chain.edges[corner.incoming_edge].end - chain.edges[corner.incoming_edge].start)
                .ok_or(MultiEdgeFlangeCornerError::InvalidInput)?;
        let second_direction =
            unit(chain.edges[corner.outgoing_edge].end - chain.edges[corner.outgoing_edge].start)
                .ok_or(MultiEdgeFlangeCornerError::InvalidInput)?;
        let layout = {
            let (first, second) = two_mut(&mut flanges, first_index, second_index)?;
            closure_layout(ClosureLayoutInput {
                first,
                second,
                corner_hint: corner.point,
                first_interior: first_direction * -1.0,
                second_interior: second_direction,
                kind,
                gap,
                overlap_ratio,
                thickness: rule.thickness,
            })?
        };
        let (first, second) = two_mut(&mut flanges, first_index, second_index)?;
        if kind == CornerClosureKind::FirstOverlap && layout.overlap_length > tolerance {
            extend(
                first,
                &layout,
                layout.first_trim.inward_normal * -1.0,
                layout.overlap_length,
                rule.thickness,
                tolerance,
            )?;
        } else if kind == CornerClosureKind::SecondOverlap && layout.overlap_length > tolerance {
            extend(
                second,
                &layout,
                layout.second_trim.inward_normal * -1.0,
                layout.overlap_length,
                rule.thickness,
                tolerance,
            )?;
        }
        let trimmed =
            apply_corner_closure_brep(&first.topology, 0, &second.topology, 0, layout, tolerance)
                .map_err(|_| MultiEdgeFlangeCornerError::Trim)?;
        update_trimmed(first, trimmed.first.topology, &trimmed.first.face_map)?;
        update_trimmed(second, trimmed.second.topology, &trimmed.second.face_map)?;
        layouts.push(layout);
    }
    Ok(MultiEdgeFlangeCornerResult {
        flanges,
        corner_layouts: layouts,
    })
}

struct ClosureLayoutInput<'a> {
    first: &'a IndependentEdgeFlangeBRep,
    second: &'a IndependentEdgeFlangeBRep,
    corner_hint: XYZ<f32>,
    first_interior: XYZ<f32>,
    second_interior: XYZ<f32>,
    kind: CornerClosureKind,
    gap: f32,
    overlap_ratio: f32,
    thickness: f32,
}

fn closure_layout(
    input: ClosureLayoutInput<'_>,
) -> Result<CornerClosureLayout, MultiEdgeFlangeCornerError> {
    let first_probe = crate::probe_analytic_face(
        &input.first.topology,
        input.first.flange_broad_face,
        PCurveDomainOptions::default(),
    )
    .map_err(|_| MultiEdgeFlangeCornerError::FaceProbe)?;
    let second_probe = crate::probe_analytic_face(
        &input.second.topology,
        input.second.flange_broad_face,
        PCurveDomainOptions::default(),
    )
    .map_err(|_| MultiEdgeFlangeCornerError::FaceProbe)?;
    let seam = unit(
        first_probe
            .outward_normal
            .cross(second_probe.outward_normal),
    )
    .ok_or(MultiEdgeFlangeCornerError::ParallelFlanges)?;
    let line = plane_line(
        first_probe.point,
        first_probe.outward_normal,
        second_probe.point,
        second_probe.outward_normal,
    )?;
    let corner = line + seam * (input.corner_hint - line).dot(seam);
    calculate_corner_closure(
        CornerClosureInput {
            corner,
            first_plane_normal: first_probe.outward_normal,
            second_plane_normal: second_probe.outward_normal,
            first_interior_direction: input.first_interior,
            second_interior_direction: input.second_interior,
            first_thickness: input.thickness,
            second_thickness: input.thickness,
        },
        CornerClosureDefinition {
            kind: input.kind,
            gap: input.gap,
            overlap_ratio: input.overlap_ratio,
        },
    )
    .map_err(|_| MultiEdgeFlangeCornerError::ClosureLayout)
}

fn extend(
    flange: &mut IndependentEdgeFlangeBRep,
    layout: &CornerClosureLayout,
    direction: XYZ<f32>,
    length: f32,
    thickness: f32,
    tolerance: f32,
) -> Result<(), MultiEdgeFlangeCornerError> {
    if length <= tolerance {
        return Ok(());
    }
    let result = extend_sheet_metal_flange_corner(
        &flange.topology,
        flange.flange_broad_face,
        layout.seam_point,
        layout.seam_direction,
        direction,
        length,
        thickness,
        &format!("multi_edge/{}/extension", flange.edge_id),
    )
    .map_err(|_| MultiEdgeFlangeCornerError::Extension)?;
    flange.base_connection_face =
        mapped_unique(&result.target_face_map, flange.base_connection_face)
            .ok_or(MultiEdgeFlangeCornerError::LostBaseConnection)?;
    flange.flange_broad_face = mapped_unique(&result.target_face_map, flange.flange_broad_face)
        .ok_or(MultiEdgeFlangeCornerError::LostBroadFace)?;
    flange.topology = result.topology;
    Ok(())
}

fn update_trimmed(
    flange: &mut IndependentEdgeFlangeBRep,
    topology: BRepTopology,
    map: &[(FaceId, FaceId)],
) -> Result<(), MultiEdgeFlangeCornerError> {
    flange.base_connection_face = mapped_unique(map, flange.base_connection_face)
        .ok_or(MultiEdgeFlangeCornerError::LostBaseConnection)?;
    flange.flange_broad_face = mapped_unique(map, flange.flange_broad_face)
        .ok_or(MultiEdgeFlangeCornerError::LostBroadFace)?;
    flange.topology = topology;
    Ok(())
}

fn mapped_unique(map: &[(FaceId, FaceId)], source: FaceId) -> Option<FaceId> {
    let values = map
        .iter()
        .filter_map(|(from, to)| (*from == source).then_some(*to))
        .collect::<Vec<_>>();
    (values.len() == 1).then_some(values[0])
}
fn flange_index(
    flanges: &[IndependentEdgeFlangeBRep],
    id: &str,
) -> Result<usize, MultiEdgeFlangeCornerError> {
    let values = flanges
        .iter()
        .enumerate()
        .filter_map(|(index, item)| (item.edge_id == id).then_some(index))
        .collect::<Vec<_>>();
    match values.as_slice() {
        [index] => Ok(*index),
        [] => Err(MultiEdgeFlangeCornerError::MissingFlange),
        _ => Err(MultiEdgeFlangeCornerError::DuplicateFlange),
    }
}
fn two_mut<T>(
    values: &mut [T],
    first: usize,
    second: usize,
) -> Result<(&mut T, &mut T), MultiEdgeFlangeCornerError> {
    if first == second || first >= values.len() || second >= values.len() {
        return Err(MultiEdgeFlangeCornerError::InvalidInput);
    }
    if first < second {
        let (before_second, from_second) = values.split_at_mut(second);
        Ok((&mut before_second[first], &mut from_second[0]))
    } else {
        let (before_first, from_first) = values.split_at_mut(first);
        Ok((&mut from_first[0], &mut before_first[second]))
    }
}
fn plane_line(
    a: XYZ<f32>,
    an: XYZ<f32>,
    b: XYZ<f32>,
    bn: XYZ<f32>,
) -> Result<XYZ<f32>, MultiEdgeFlangeCornerError> {
    let cross = an.cross(bn);
    let denominator = cross.dot(cross);
    if denominator <= 1.0e-12 {
        return Err(MultiEdgeFlangeCornerError::ParallelFlanges);
    }
    Ok((bn.cross(cross) * an.dot(a) + cross.cross(an) * bn.dot(b)) / denominator)
}
fn validate(
    chain: &OrderedSheetMetalEdgeChain,
    flanges: &[IndependentEdgeFlangeBRep],
    gap: f32,
    overlap: f32,
    rule: SheetMetalRule,
    tolerance: f32,
) -> Result<(), MultiEdgeFlangeCornerError> {
    if chain.edges.is_empty()
        || flanges.len() != chain.edges.len()
        || !gap.is_finite()
        || gap < 0.0
        || !overlap.is_finite()
        || overlap < 0.0
        || !tolerance.is_finite()
        || tolerance <= 0.0
        || rule.validate().is_err()
        || flanges
            .iter()
            .any(|item| item.topology.validate().is_err() || item.topology.solids.len() != 1)
    {
        Err(MultiEdgeFlangeCornerError::InvalidInput)
    } else {
        Ok(())
    }
}
fn unit(value: XYZ<f32>) -> Option<XYZ<f32>> {
    let length = value.length();
    (length.is_finite() && length > 1.0e-8).then(|| value / length)
}
