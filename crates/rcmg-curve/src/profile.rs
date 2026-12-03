//! 闭合离散截面的弧长重采样与接缝对应。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use crate::scalar::is_finite;

/// 闭合截面对应错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClosedSectionError {
    /// 截面或目标采样数不足。
    InsufficientPoints,
    /// 截面包含非有限坐标或容差无效。
    NonFiniteInput,
    /// 截面周长或归一化尺度退化。
    DegenerateSection,
    /// 截面序列不足。
    InsufficientSections,
}

impl core::fmt::Display for ClosedSectionError {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::InsufficientPoints => write!(formatter, "闭合截面至少需要三个采样点"),
            Self::NonFiniteInput => write!(formatter, "闭合截面坐标或容差不是有限值"),
            Self::DegenerateSection => write!(formatter, "闭合截面的周长或尺度退化"),
            Self::InsufficientSections => write!(formatter, "截面对应至少需要两个截面"),
        }
    }
}

impl core::error::Error for ClosedSectionError {}

/// 闭合截面序列对应选项。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosedSectionOptions<T: FloatScalar> {
    /// 统一采样点数。`None` 使用输入截面的最大点数。
    pub sample_count: Option<usize>,
    /// 长度和退化判断容差。
    pub tolerance: T,
    /// 是否允许反转后续截面以统一绕向。
    pub allow_reverse: bool,
}

/// 按闭合折线弧长均匀重采样截面。
pub fn resample_closed_section<T: FloatScalar>(
    points: &[XYZ<T>],
    sample_count: usize,
    tolerance: T,
) -> Result<Vec<XYZ<T>>, ClosedSectionError> {
    validate(points, sample_count, tolerance)?;
    let mut lengths = Vec::with_capacity(points.len());
    let mut perimeter = T::ZERO;
    for index in 0..points.len() {
        let length = (points[(index + 1) % points.len()] - points[index]).length();
        if !is_finite(length) {
            return Err(ClosedSectionError::NonFiniteInput);
        }
        if length <= tolerance {
            return Err(ClosedSectionError::DegenerateSection);
        }
        lengths.push(length);
        perimeter = perimeter + length;
    }
    if perimeter <= tolerance {
        return Err(ClosedSectionError::DegenerateSection);
    }

    let mut output = Vec::with_capacity(sample_count);
    let step = perimeter / T::from_f32(sample_count as f32);
    let mut edge = 0;
    let mut edge_start_distance = T::ZERO;
    for sample in 0..sample_count {
        let target = step * T::from_f32(sample as f32);
        while edge + 1 < lengths.len() && target > edge_start_distance + lengths[edge] {
            edge_start_distance = edge_start_distance + lengths[edge];
            edge += 1;
        }
        let parameter = (target - edge_start_distance) / lengths[edge];
        output.push(points[edge] + (points[(edge + 1) % points.len()] - points[edge]) * parameter);
    }
    Ok(output)
}

/// 将等点数候选截面旋转接缝并按需反向，使其与参考截面的归一化平方距离最小。
pub fn align_closed_section<T: FloatScalar>(
    reference: &[XYZ<T>],
    candidate: &[XYZ<T>],
    allow_reverse: bool,
    tolerance: T,
) -> Result<Vec<XYZ<T>>, ClosedSectionError> {
    if reference.len() < 3 || reference.len() != candidate.len() {
        return Err(ClosedSectionError::InsufficientPoints);
    }
    let reference_normalized = normalize_shape(reference, tolerance)?;
    let forward_normalized = normalize_shape(candidate, tolerance)?;
    let reversed = candidate.iter().rev().copied().collect::<Vec<_>>();
    let reversed_normalized = allow_reverse
        .then(|| normalize_shape(&reversed, tolerance))
        .transpose()?;
    let mut best_cost = None;
    let mut best_shift = 0;
    let mut best_reversed = false;
    for (is_reversed, normalized) in core::iter::once((false, &forward_normalized))
        .chain(reversed_normalized.as_ref().map(|values| (true, values)))
    {
        for shift in 0..candidate.len() {
            let cost =
                reference_normalized
                    .iter()
                    .enumerate()
                    .fold(T::ZERO, |sum, (index, point)| {
                        let delta = *point - normalized[(index + shift) % normalized.len()];
                        sum + delta.dot(delta)
                    });
            if best_cost.is_none_or(|current| cost < current) {
                best_cost = Some(cost);
                best_shift = shift;
                best_reversed = is_reversed;
            }
        }
    }
    let source = if best_reversed { &reversed } else { candidate };
    Ok((0..source.len())
        .map(|index| source[(index + best_shift) % source.len()])
        .collect())
}

/// 对闭合截面序列统一采样并逐段建立尺度无关的最小扭转对应。
pub fn correspond_closed_sections<T: FloatScalar>(
    sections: &[Vec<XYZ<T>>],
    options: ClosedSectionOptions<T>,
) -> Result<Vec<Vec<XYZ<T>>>, ClosedSectionError> {
    if sections.len() < 2 {
        return Err(ClosedSectionError::InsufficientSections);
    }
    let sample_count = options
        .sample_count
        .unwrap_or_else(|| sections.iter().map(Vec::len).max().unwrap_or(0));
    let mut output: Vec<Vec<XYZ<T>>> = Vec::with_capacity(sections.len());
    for section in sections {
        let sampled = resample_closed_section(section, sample_count, options.tolerance)?;
        let aligned = if let Some(previous) = output.last() {
            align_closed_section(previous, &sampled, options.allow_reverse, options.tolerance)?
        } else {
            sampled
        };
        output.push(aligned);
    }
    Ok(output)
}

fn normalize_shape<T: FloatScalar>(
    points: &[XYZ<T>],
    tolerance: T,
) -> Result<Vec<XYZ<T>>, ClosedSectionError> {
    let divisor = T::from_f32(points.len() as f32);
    let center = points
        .iter()
        .copied()
        .fold(zero(), |sum, point| sum + point)
        / divisor;
    let scale = (points.iter().fold(T::ZERO, |sum, point| {
        let delta = *point - center;
        sum + delta.dot(delta)
    }) / divisor)
        .sqrt();
    if !is_finite(scale) || scale <= tolerance {
        return Err(ClosedSectionError::DegenerateSection);
    }
    Ok(points
        .iter()
        .map(|point| (*point - center) / scale)
        .collect())
}

fn validate<T: FloatScalar>(
    points: &[XYZ<T>],
    sample_count: usize,
    tolerance: T,
) -> Result<(), ClosedSectionError> {
    if points.len() < 3 || sample_count < 3 {
        return Err(ClosedSectionError::InsufficientPoints);
    }
    if !is_finite(tolerance)
        || tolerance <= T::ZERO
        || points
            .iter()
            .any(|point| !is_finite(point.x) || !is_finite(point.y) || !is_finite(point.z))
    {
        return Err(ClosedSectionError::NonFiniteInput);
    }
    Ok(())
}

fn zero<T: FloatScalar>() -> XYZ<T> {
    XYZ::new(T::ZERO, T::ZERO, T::ZERO)
}
