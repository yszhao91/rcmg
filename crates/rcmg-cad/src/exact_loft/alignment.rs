//! 连接器、轮廓循环对齐与尺度归一化。
use super::{ExactLoftConnector, ExactLoftSection};
use crate::ExactProfileLoop;
use alloc::vec::Vec;
use rcmg_core::XYZ;
pub(super) fn align_sections(
    sections: &mut [ExactLoftSection],
    connectors: &[ExactLoftConnector],
) -> Result<(), &'static str> {
    for index in 1..sections.len() {
        let (previous_values, current_values) = sections.split_at_mut(index);
        let previous = &previous_values[index - 1];
        let current = &mut current_values[0];
        let outer_shift = connector_shift(
            connectors,
            0,
            index,
            &previous.region.outer,
            &current.region.outer,
        )?;
        align_loop(
            &previous.region.outer,
            &mut current.region.outer,
            outer_shift,
        )?;
        for hole in 0..current.region.holes.len() {
            let previous_loop = &previous.region.holes[hole];
            let shift = connector_shift(
                connectors,
                hole + 1,
                index,
                previous_loop,
                &current.region.holes[hole],
            )?;
            align_loop(previous_loop, &mut current.region.holes[hole], shift)?;
        }
    }
    verify_connectors(sections, connectors)
}
fn align_loop(
    previous: &ExactProfileLoop,
    current: &mut ExactProfileLoop,
    explicit_shift: Option<usize>,
) -> Result<(), &'static str> {
    if previous.edges.len() != current.edges.len() {
        return Err("放样截面边数不一致，需要分段连接器");
    }
    let (a_center, a_scale) = normalization(previous);
    let (b_center, b_scale) = normalization(current);
    let count = current.edges.len();
    let best = explicit_shift.unwrap_or_else(|| {
        (0..count)
            .min_by(|left, right| {
                cost(
                    previous, current, *left, a_center, a_scale, b_center, b_scale,
                )
                .total_cmp(&cost(
                    previous, current, *right, a_center, a_scale, b_center, b_scale,
                ))
            })
            .unwrap_or(0)
    });
    current.edges.rotate_left(best);
    Ok(())
}
pub(super) fn validate_connectors(
    connectors: &[ExactLoftConnector],
    section_count: usize,
    hole_count: usize,
) -> Result<(), &'static str> {
    let mut ids = Vec::new();
    for connector in connectors {
        if connector.id.trim().is_empty() || ids.contains(&connector.id) {
            return Err("放样连接器 ID 为空或重复");
        }
        ids.push(connector.id.clone());
        if connector.loop_index > hole_count {
            return Err("放样连接器环索引越界");
        }
        if connector.source_names.len() != section_count {
            return Err("放样连接器点数必须等于截面数");
        }
    }
    Ok(())
}
fn connector_shift(
    connectors: &[ExactLoftConnector],
    loop_index: usize,
    section: usize,
    previous: &ExactProfileLoop,
    current: &ExactProfileLoop,
) -> Result<Option<usize>, &'static str> {
    let Some(connector) = connectors.iter().find(|item| item.loop_index == loop_index) else {
        return Ok(None);
    };
    let previous_source = connector
        .source_names
        .get(section - 1)
        .ok_or("放样连接器缺少前一截面来源")?;
    let current_source = connector
        .source_names
        .get(section)
        .ok_or("放样连接器缺少当前截面来源")?;
    let previous_index = previous
        .edges
        .iter()
        .position(|edge| source_matches(&edge.source_name, previous_source))
        .ok_or("放样连接器没有命中前一截面边")?;
    let current_index = current
        .edges
        .iter()
        .position(|edge| source_matches(&edge.source_name, current_source))
        .ok_or("放样连接器没有命中当前截面边")?;
    Ok(Some(
        (current_index + current.edges.len() - previous_index) % current.edges.len(),
    ))
}
fn verify_connectors(
    sections: &[ExactLoftSection],
    connectors: &[ExactLoftConnector],
) -> Result<(), &'static str> {
    for connector in connectors {
        let mut expected = None;
        for (section_index, section) in sections.iter().enumerate() {
            let loop_item = if connector.loop_index == 0 {
                &section.region.outer
            } else {
                &section.region.holes[connector.loop_index - 1]
            };
            let source = &connector.source_names[section_index];
            let index = loop_item
                .edges
                .iter()
                .position(|edge| source_matches(&edge.source_name, source))
                .ok_or("放样连接器来源边失效")?;
            if let Some(value) = expected {
                if value != index {
                    return Err("多个放样连接器的环向顺序不一致");
                }
            } else {
                expected = Some(index);
            }
        }
    }
    Ok(())
}
fn source_matches(exact: &str, requested: &str) -> bool {
    exact == requested
        || exact
            .strip_prefix(requested)
            .is_some_and(|tail| tail.starts_with('@'))
}
fn normalization(value: &ExactProfileLoop) -> (XYZ<f32>, f32) {
    let center = value
        .edges
        .iter()
        .fold(XYZ::new(0.0, 0.0, 0.0), |sum, edge| sum + edge.start)
        / value.edges.len().max(1) as f32;
    let scale = (value
        .edges
        .iter()
        .map(|edge| (edge.start - center).length().powi(2))
        .sum::<f32>()
        / value.edges.len().max(1) as f32)
        .sqrt()
        .max(1.0e-8);
    (center, scale)
}
fn cost(
    a: &ExactProfileLoop,
    b: &ExactProfileLoop,
    shift: usize,
    ac: XYZ<f32>,
    asize: f32,
    bc: XYZ<f32>,
    bsize: f32,
) -> f32 {
    a.edges
        .iter()
        .enumerate()
        .map(|(index, edge)| {
            ((edge.start - ac) / asize
                - (b.edges[(index + shift) % b.edges.len()].start - bc) / bsize)
                .length()
                .powi(2)
        })
        .sum()
}
