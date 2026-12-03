//! 含孔平面面板按两条平行折弯切线进行多区域分区。

extern crate alloc;

mod cutout;

use alloc::{collections::BTreeMap, vec::Vec};
use core::fmt;

use crate::sheet_metal_flat_tessellation::triangulate_flat_panel;

/// 一个保持外环及孔环关系的二维面板区域。
#[derive(Debug, Clone, PartialEq)]
pub struct FlatPanelRegion {
    #[doc = "材料区域的逆时针外环。"]
    pub outer: Vec<[f32; 2]>,
    #[doc = "材料区域内的顺时针孔环集合。"]
    pub holes: Vec<Vec<[f32; 2]>>,
}

/// 固定区、待替换折弯带和移动区的完整分区结果。
#[derive(Debug, Clone, PartialEq)]
pub struct FlatPanelBendPartition {
    #[doc = "折弯带固定侧的材料区域。"]
    pub fixed_regions: Vec<FlatPanelRegion>,
    #[doc = "两条切线之间的折弯带材料区域。"]
    pub bend_regions: Vec<FlatPanelRegion>,
    #[doc = "折弯带移动侧的材料区域。"]
    pub moving_regions: Vec<FlatPanelRegion>,
}

/// 二维折弯带由固定切线、移动切线及固定指向移动的单位方向定义。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FlatBendStrip {
    #[doc = "固定侧切线的起点。"]
    pub fixed_tangent_start: [f32; 2],
    #[doc = "固定侧切线的终点。"]
    pub fixed_tangent_end: [f32; 2],
    #[doc = "移动侧切线的起点。"]
    pub moving_tangent_start: [f32; 2],
    #[doc = "移动侧切线的终点。"]
    pub moving_tangent_end: [f32; 2],
    #[doc = "从固定侧指向移动侧的单位方向。"]
    pub moving_side_direction: [f32; 2],
}

/// 面板折弯分区失败。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlatPanelPartitionError {
    #[doc = "几何容差不是有限正数。"]
    InvalidTolerance,
    #[doc = "折弯带切线或移动侧方向无效。"]
    InvalidStrip,
    #[doc = "面板外环无效或退化。"]
    InvalidPanel,
    #[doc = "裁切孔环无效、退化或位于面板之外。"]
    InvalidCutout,
    #[doc = "裁切后的边界存在非流形连接。"]
    NonManifoldBoundary,
    #[doc = "分割结果缺少固定区、折弯区或移动区。"]
    MissingZone,
}

impl fmt::Display for FlatPanelPartitionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidTolerance => "面板分区容差无效",
            Self::InvalidStrip => "折弯切线退化、不平行或移动侧方向无效",
            Self::InvalidPanel => "面板外环、孔环或三角化结果无效",
            Self::InvalidCutout => "制造切口必须是有限、非退化的凸闭合轮廓",
            Self::NonManifoldBoundary => "分区后的边界不是可追踪二维流形",
            Self::MissingZone => "折弯带没有同时切出固定区、折弯区和移动区",
        })
    }
}

/// 将任意凹面板及孔洞分成固定区、折弯区和移动区，可返回多个断开区域。
pub fn partition_flat_panel_by_bend_strip(
    loops: &[Vec<[f32; 2]>],
    strip: FlatBendStrip,
    tolerance: f32,
) -> Result<FlatPanelBendPartition, FlatPanelPartitionError> {
    partition_flat_panel_by_bend_strip_with_cutouts(loops, strip, &[], tolerance)
}

/// 在分区前从材料中扣除多个凸制造切口。
pub fn partition_flat_panel_by_bend_strip_with_cutouts(
    loops: &[Vec<[f32; 2]>],
    strip: FlatBendStrip,
    cutouts: &[Vec<[f32; 2]>],
    tolerance: f32,
) -> Result<FlatPanelBendPartition, FlatPanelPartitionError> {
    if !tolerance.is_finite() || tolerance <= 0.0 {
        return Err(FlatPanelPartitionError::InvalidTolerance);
    }
    let direction =
        unit(strip.moving_side_direction).ok_or(FlatPanelPartitionError::InvalidStrip)?;
    let fixed_axis = unit(sub(strip.fixed_tangent_end, strip.fixed_tangent_start))
        .ok_or(FlatPanelPartitionError::InvalidStrip)?;
    let moving_axis = unit(sub(strip.moving_tangent_end, strip.moving_tangent_start))
        .ok_or(FlatPanelPartitionError::InvalidStrip)?;
    let width = dot(
        sub(strip.moving_tangent_start, strip.fixed_tangent_start),
        direction,
    );
    if fixed_axis[0] * moving_axis[0] + fixed_axis[1] * moving_axis[1] < 1.0 - 1.0e-5
        || dot(fixed_axis, direction).abs() > 1.0e-5
        || width <= tolerance
        || distance_to_line(
            strip.moving_tangent_start,
            strip.fixed_tangent_start,
            direction,
            width,
        ) > tolerance
        || distance_to_line(
            strip.moving_tangent_end,
            strip.fixed_tangent_start,
            direction,
            width,
        ) > tolerance
    {
        return Err(FlatPanelPartitionError::InvalidStrip);
    }
    let triangles =
        triangulate_flat_panel(loops).map_err(|_| FlatPanelPartitionError::InvalidPanel)?;
    let cutouts =
        cutout::prepare(cutouts, tolerance).map_err(|_| FlatPanelPartitionError::InvalidCutout)?;
    let mut fixed = Vec::new();
    let mut bend = Vec::new();
    let mut moving = Vec::new();
    for triangle in triangles {
        let polygon = triangle.into_iter().collect::<Vec<_>>();
        for polygon in cutout::subtract(polygon, &cutouts, tolerance) {
            push_clipped(
                &mut fixed,
                clip_less(
                    &polygon,
                    strip.fixed_tangent_start,
                    direction,
                    0.0,
                    tolerance,
                ),
            );
            let middle = clip_greater(
                &polygon,
                strip.fixed_tangent_start,
                direction,
                0.0,
                tolerance,
            );
            push_clipped(
                &mut bend,
                clip_less(
                    &middle,
                    strip.fixed_tangent_start,
                    direction,
                    width,
                    tolerance,
                ),
            );
            push_clipped(
                &mut moving,
                clip_greater(
                    &polygon,
                    strip.fixed_tangent_start,
                    direction,
                    width,
                    tolerance,
                ),
            );
        }
    }
    let result = FlatPanelBendPartition {
        fixed_regions: rebuild_regions(&fixed, tolerance)?,
        bend_regions: rebuild_regions(&bend, tolerance)?,
        moving_regions: rebuild_regions(&moving, tolerance)?,
    };
    if result.fixed_regions.is_empty()
        || result.bend_regions.is_empty()
        || result.moving_regions.is_empty()
    {
        return Err(FlatPanelPartitionError::MissingZone);
    }
    Ok(result)
}

fn push_clipped(output: &mut Vec<Vec<[f32; 2]>>, polygon: Vec<[f32; 2]>) {
    if polygon.len() >= 3 && signed_area(&polygon).abs() > 1.0e-10 {
        output.push(polygon);
    }
}

fn clip_less(
    polygon: &[[f32; 2]],
    origin: [f32; 2],
    normal: [f32; 2],
    bound: f32,
    tolerance: f32,
) -> Vec<[f32; 2]> {
    clip(polygon, origin, normal, bound, false, tolerance)
}

fn clip_greater(
    polygon: &[[f32; 2]],
    origin: [f32; 2],
    normal: [f32; 2],
    bound: f32,
    tolerance: f32,
) -> Vec<[f32; 2]> {
    clip(polygon, origin, normal, bound, true, tolerance)
}

fn clip(
    polygon: &[[f32; 2]],
    origin: [f32; 2],
    normal: [f32; 2],
    bound: f32,
    greater: bool,
    tolerance: f32,
) -> Vec<[f32; 2]> {
    if polygon.is_empty() {
        return Vec::new();
    }
    let mut output = Vec::new();
    for index in 0..polygon.len() {
        let start = polygon[index];
        let end = polygon[(index + 1) % polygon.len()];
        let a = dot(sub(start, origin), normal) - bound;
        let b = dot(sub(end, origin), normal) - bound;
        let a_inside = if greater {
            a >= -tolerance
        } else {
            a <= tolerance
        };
        let b_inside = if greater {
            b >= -tolerance
        } else {
            b <= tolerance
        };
        if a_inside {
            push_unique(&mut output, start, tolerance);
        }
        if a_inside != b_inside {
            let denominator = a - b;
            if denominator.abs() > tolerance {
                let fraction = (a / denominator).clamp(0.0, 1.0);
                push_unique(
                    &mut output,
                    add(start, scale(sub(end, start), fraction)),
                    tolerance,
                );
            }
        }
    }
    if output.len() > 1
        && distance2(output[0], *output.last().unwrap_or(&output[0])) <= tolerance * tolerance
    {
        output.pop();
    }
    output
}

#[derive(Clone, Copy)]
struct BoundaryEdge {
    start: Key,
    end: Key,
    start_point: [f32; 2],
    end_point: [f32; 2],
}
type Key = (i64, i64);

fn rebuild_regions(
    polygons: &[Vec<[f32; 2]>],
    tolerance: f32,
) -> Result<Vec<FlatPanelRegion>, FlatPanelPartitionError> {
    let mut boundary = BTreeMap::<(Key, Key), BoundaryEdge>::new();
    for polygon in polygons {
        for index in 0..polygon.len() {
            let start = polygon[index];
            let end = polygon[(index + 1) % polygon.len()];
            let a = key(start, tolerance);
            let b = key(end, tolerance);
            if a == b {
                continue;
            }
            let canonical = if a < b { (a, b) } else { (b, a) };
            if boundary.remove(&canonical).is_none() {
                boundary.insert(
                    canonical,
                    BoundaryEdge {
                        start: a,
                        end: b,
                        start_point: start,
                        end_point: end,
                    },
                );
            }
        }
    }
    let mut edges = boundary.into_values().collect::<Vec<_>>();
    let mut loops = Vec::new();
    while let Some(first) = edges.pop() {
        let mut points = vec![first.start_point, first.end_point];
        let start = first.start;
        let mut current = first.end;
        while current != start {
            let matches = edges
                .iter()
                .enumerate()
                .filter(|(_, edge)| edge.start == current)
                .map(|(index, _)| index)
                .collect::<Vec<_>>();
            if matches.len() != 1 {
                return Err(FlatPanelPartitionError::NonManifoldBoundary);
            }
            let edge = edges.swap_remove(matches[0]);
            points.push(edge.end_point);
            current = edge.end;
            if points.len() > boundary_limit(polygons) {
                return Err(FlatPanelPartitionError::NonManifoldBoundary);
            }
        }
        points.pop();
        simplify_loop(&mut points, tolerance);
        if points.len() < 3 {
            return Err(FlatPanelPartitionError::NonManifoldBoundary);
        }
        loops.push(points);
    }
    let mut regions = loops
        .iter()
        .filter(|item| signed_area(item) > 0.0)
        .map(|outer| FlatPanelRegion {
            outer: outer.clone(),
            holes: Vec::new(),
        })
        .collect::<Vec<_>>();
    for hole in loops.into_iter().filter(|item| signed_area(item) < 0.0) {
        let owner = regions
            .iter_mut()
            .filter(|region| point_in_polygon(hole[0], &region.outer))
            .min_by(|left, right| signed_area(&left.outer).total_cmp(&signed_area(&right.outer)))
            .ok_or(FlatPanelPartitionError::NonManifoldBoundary)?;
        owner.holes.push(hole);
    }
    Ok(regions)
}

fn boundary_limit(polygons: &[Vec<[f32; 2]>]) -> usize {
    polygons
        .iter()
        .map(Vec::len)
        .sum::<usize>()
        .saturating_add(1)
}
fn simplify_loop(points: &mut Vec<[f32; 2]>, tolerance: f32) {
    if points.len() < 3 {
        return;
    }
    let mut changed = true;
    while changed && points.len() >= 3 {
        changed = false;
        for index in 0..points.len() {
            let previous = points[(index + points.len() - 1) % points.len()];
            let current = points[index];
            let next = points[(index + 1) % points.len()];
            let incoming = sub(current, previous);
            let outgoing = sub(next, current);
            let incoming_length = dot(incoming, incoming).sqrt();
            let outgoing_length = dot(outgoing, outgoing).sqrt();
            let duplicate = incoming_length <= tolerance || outgoing_length <= tolerance;
            let collinear = !duplicate
                && (incoming[0] * outgoing[1] - incoming[1] * outgoing[0]).abs()
                    <= tolerance * incoming_length * outgoing_length
                && dot(incoming, outgoing) > 0.0;
            if duplicate || collinear {
                points.remove(index);
                changed = true;
                break;
            }
        }
    }
}
fn key(point: [f32; 2], tolerance: f32) -> Key {
    (
        (point[0] / tolerance).round() as i64,
        (point[1] / tolerance).round() as i64,
    )
}
fn push_unique(output: &mut Vec<[f32; 2]>, point: [f32; 2], tolerance: f32) {
    if output
        .last()
        .is_none_or(|last| distance2(*last, point) > tolerance * tolerance)
    {
        output.push(point);
    }
}
fn point_in_polygon(point: [f32; 2], ring: &[[f32; 2]]) -> bool {
    let mut result = false;
    for index in 0..ring.len() {
        let a = ring[index];
        let b = ring[(index + 1) % ring.len()];
        let crosses_scanline = (a[1] > point[1]) != (b[1] > point[1]);
        let crossing_x = (b[0] - a[0]) * (point[1] - a[1]) / (b[1] - a[1]) + a[0];
        if crosses_scanline && point[0] < crossing_x {
            result = !result;
        }
    }
    result
}
fn signed_area(points: &[[f32; 2]]) -> f32 {
    (0..points.len())
        .map(|i| {
            let a = points[i];
            let b = points[(i + 1) % points.len()];
            a[0] * b[1] - b[0] * a[1]
        })
        .sum::<f32>()
        * 0.5
}
fn distance_to_line(point: [f32; 2], origin: [f32; 2], normal: [f32; 2], expected: f32) -> f32 {
    (dot(sub(point, origin), normal) - expected).abs()
}
fn unit(value: [f32; 2]) -> Option<[f32; 2]> {
    let length = dot(value, value).sqrt();
    (length.is_finite() && length > 1.0e-8).then(|| scale(value, 1.0 / length))
}
fn dot(a: [f32; 2], b: [f32; 2]) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}
fn add(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] + b[0], a[1] + b[1]]
}
fn sub(a: [f32; 2], b: [f32; 2]) -> [f32; 2] {
    [a[0] - b[0], a[1] - b[1]]
}
fn scale(a: [f32; 2], value: f32) -> [f32; 2] {
    [a[0] * value, a[1] * value]
}
fn distance2(a: [f32; 2], b: [f32; 2]) -> f32 {
    let d = sub(a, b);
    dot(d, d)
}
