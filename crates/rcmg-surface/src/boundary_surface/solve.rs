//! 四边轨迹规范化、Bernstein 插值和高阶控制列约束。

extern crate alloc;

use alloc::{vec, vec::Vec};
use rcmg_core::XYZ;

use super::{
    BoundarySurfaceBuild, BoundarySurfaceConstraint, BoundarySurfaceDefinition,
    BoundarySurfaceError, BoundarySurfaceOptions,
};
use crate::{NurbsSurface, SurfaceBoundaryDifferential, SurfaceContinuityLevel};

struct CanonicalBoundaries {
    samples: [Vec<SurfaceBoundaryDifferential>; 4],
    reversed: [bool; 4],
    maximum_corner_error: f32,
}

type GridIndex = (usize, usize);

struct ConstraintIndices {
    base: GridIndex,
    opposite: GridIndex,
    first: GridIndex,
    second: GridIndex,
}

pub(super) fn build(
    definition: &BoundarySurfaceDefinition,
    options: BoundarySurfaceOptions,
) -> Result<BoundarySurfaceBuild, BoundarySurfaceError> {
    validate(definition, options)?;
    let count = options.control_count;
    let CanonicalBoundaries {
        samples: boundaries,
        reversed,
        maximum_corner_error,
    } = canonical_boundaries(definition, count)?;
    if maximum_corner_error > options.corner_tolerance {
        return Err(BoundarySurfaceError::CornerMismatch);
    }
    let matrix = bernstein_matrix(count);
    let controls = boundaries
        .iter()
        .map(|boundary| {
            solve_points(
                &matrix,
                &boundary
                    .iter()
                    .map(|sample| sample.point)
                    .collect::<Vec<_>>(),
                options.pivot_tolerance,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut grid = coons_grid(&controls);
    apply_constraints(&mut grid, &boundaries, definition)?;
    let degree = count - 1;
    let knots = bezier_knots(count);
    let surface = NurbsSurface::new(grid, knots.clone(), knots, degree, degree);
    let corner_constraints_relaxed = [
        definition.bottom.continuity,
        definition.right.continuity,
        definition.top.continuity,
        definition.left.continuity,
    ]
    .iter()
    .any(|level| *level >= SurfaceContinuityLevel::G1);
    let continuity_reports =
        super::quality::verify(&surface, &boundaries, definition, options.verification)?;
    if options.require_requested_continuity {
        let requested = [
            definition.bottom.continuity,
            definition.right.continuity,
            definition.top.continuity,
            definition.left.continuity,
        ];
        if continuity_reports
            .iter()
            .zip(requested)
            .any(|(report, target)| report.achieved < target)
        {
            return Err(BoundarySurfaceError::ContinuityNotAchieved);
        }
    }
    Ok(BoundarySurfaceBuild {
        surface,
        reversed_boundaries: reversed,
        maximum_corner_error,
        corner_constraints_relaxed,
        continuity_reports,
    })
}

fn canonical_boundaries(
    definition: &BoundarySurfaceDefinition,
    count: usize,
) -> Result<CanonicalBoundaries, BoundarySurfaceError> {
    let mut bottom = resample(&definition.bottom, count)?;
    let mut right = resample(&definition.right, count)?;
    let mut top = resample(&definition.top, count)?;
    let mut left = resample(&definition.left, count)?;
    let mut reversed = [false; 4];
    if endpoint_choice(bottom[count - 1].point, &right) {
        reverse(&mut right);
        reversed[1] = true;
    }
    if (top[count - 1].point - right[count - 1].point).length()
        > (top[0].point - right[count - 1].point).length()
    {
        reverse(&mut top);
        reversed[2] = true;
    }
    if endpoint_choice(bottom[0].point, &left) {
        reverse(&mut left);
        reversed[3] = true;
    }
    let errors = [
        (bottom[0].point - left[0].point).length(),
        (bottom[count - 1].point - right[0].point).length(),
        (top[0].point - left[count - 1].point).length(),
        (top[count - 1].point - right[count - 1].point).length(),
    ];
    let maximum = errors.into_iter().fold(0.0_f32, f32::max);
    average_corner(&mut bottom[0], &mut left[0]);
    average_corner(&mut bottom[count - 1], &mut right[0]);
    average_corner(&mut top[0], &mut left[count - 1]);
    average_corner(&mut top[count - 1], &mut right[count - 1]);
    Ok(CanonicalBoundaries {
        samples: [bottom, right, top, left],
        reversed,
        maximum_corner_error: maximum,
    })
}

fn resample(
    constraint: &BoundarySurfaceConstraint,
    count: usize,
) -> Result<Vec<SurfaceBoundaryDifferential>, BoundarySurfaceError> {
    let source = &constraint.trace.samples;
    let mut cumulative = vec![0.0];
    for pair in source.windows(2) {
        cumulative.push(
            cumulative.last().copied().unwrap_or(0.0) + (pair[1].point - pair[0].point).length(),
        );
    }
    let total = *cumulative
        .last()
        .ok_or(BoundarySurfaceError::InvalidBoundary)?;
    if !total.is_finite() || total <= f32::EPSILON {
        return Err(BoundarySurfaceError::InvalidBoundary);
    }
    (0..count)
        .map(|index| {
            let distance = total * index as f32 / (count - 1) as f32;
            let segment = cumulative
                .windows(2)
                .position(|span| distance <= span[1])
                .unwrap_or(source.len() - 2);
            let span = cumulative[segment + 1] - cumulative[segment];
            let local = if span <= f32::EPSILON {
                0.0
            } else {
                (distance - cumulative[segment]) / span
            };
            interpolate(source[segment], source[segment + 1], local)
        })
        .collect()
}

fn interpolate(
    first: SurfaceBoundaryDifferential,
    second: SurfaceBoundaryDifferential,
    parameter: f32,
) -> Result<SurfaceBoundaryDifferential, BoundarySurfaceError> {
    let blend = |a: XYZ<f32>, b: XYZ<f32>| a + (b - a) * parameter;
    Ok(SurfaceBoundaryDifferential {
        point: blend(first.point, second.point),
        boundary_tangent: unit(blend(first.boundary_tangent, second.boundary_tangent))?,
        normal: unit(aligned_blend(first.normal, second.normal, parameter))?,
        cross_boundary_curvature: blend(
            first.cross_boundary_curvature,
            second.cross_boundary_curvature,
        ),
    })
}

fn bernstein_matrix(count: usize) -> Vec<Vec<f32>> {
    let degree = count - 1;
    (0..count)
        .map(|row| {
            let parameter = row as f32 / degree as f32;
            (0..count)
                .map(|column| {
                    binomial(degree, column)
                        * parameter.powi(column as i32)
                        * (1.0 - parameter).powi((degree - column) as i32)
                })
                .collect()
        })
        .collect()
}

fn solve_points(
    matrix: &[Vec<f32>],
    values: &[XYZ<f32>],
    tolerance: f32,
) -> Result<Vec<XYZ<f32>>, BoundarySurfaceError> {
    let count = values.len();
    let mut coefficients = matrix.to_vec();
    let mut result = values.to_vec();
    for column in 0..count {
        let pivot = (column..count)
            .max_by(|left, right| {
                coefficients[*left][column]
                    .abs()
                    .total_cmp(&coefficients[*right][column].abs())
            })
            .ok_or(BoundarySurfaceError::SingularInterpolation)?;
        if coefficients[pivot][column].abs() <= tolerance {
            return Err(BoundarySurfaceError::SingularInterpolation);
        }
        coefficients.swap(column, pivot);
        result.swap(column, pivot);
        let divisor = coefficients[column][column];
        for value in &mut coefficients[column][column..] {
            *value /= divisor;
        }
        result[column] /= divisor;
        let pivot_coefficients = coefficients[column].clone();
        let pivot_result = result[column];
        for row in 0..count {
            if row == column {
                continue;
            }
            let factor = coefficients[row][column];
            for index in column..count {
                coefficients[row][index] -= factor * pivot_coefficients[index];
            }
            result[row] -= pivot_result * factor;
        }
    }
    Ok(result)
}

fn coons_grid(boundaries: &[Vec<XYZ<f32>>]) -> Vec<Vec<XYZ<f32>>> {
    let count = boundaries[0].len();
    let bottom = &boundaries[0];
    let right = &boundaries[1];
    let top = &boundaries[2];
    let left = &boundaries[3];
    let mut grid = vec![vec![XYZ::new(0.0, 0.0, 0.0); count]; count];
    for (u_index, row) in grid.iter_mut().enumerate() {
        let u = u_index as f32 / (count - 1) as f32;
        for (v_index, point) in row.iter_mut().enumerate() {
            let v = v_index as f32 / (count - 1) as f32;
            let cross = left[v_index] * (1.0 - u)
                + right[v_index] * u
                + bottom[u_index] * (1.0 - v)
                + top[u_index] * v;
            let bilinear = bottom[0] * ((1.0 - u) * (1.0 - v))
                + bottom[count - 1] * (u * (1.0 - v))
                + top[0] * ((1.0 - u) * v)
                + top[count - 1] * (u * v);
            *point = cross - bilinear;
        }
    }
    grid
}

fn apply_constraints(
    grid: &mut [Vec<XYZ<f32>>],
    boundaries: &[Vec<SurfaceBoundaryDifferential>; 4],
    definition: &BoundarySurfaceDefinition,
) -> Result<(), BoundarySurfaceError> {
    let count = grid.len();
    let degree = (count - 1) as f32;
    let mut sum = vec![vec![XYZ::new(0.0, 0.0, 0.0); count]; count];
    let mut weights = vec![vec![0_u8; count]; count];
    for (side, boundary_samples) in boundaries.iter().enumerate() {
        let constraint = match side {
            0 => &definition.bottom,
            1 => &definition.right,
            2 => &definition.top,
            _ => &definition.left,
        };
        if constraint.continuity < SurfaceContinuityLevel::G1 {
            continue;
        }
        for (index, boundary) in boundary_samples
            .iter()
            .copied()
            .enumerate()
            .take(count - 1)
            .skip(1)
        {
            let ConstraintIndices {
                base,
                opposite,
                first,
                second,
            } = indices(side, index, count);
            let toward = grid[opposite.0][opposite.1] - grid[base.0][base.1];
            let mut direction = boundary.normal.cross(boundary.boundary_tangent);
            if direction.dot(toward) < 0.0 {
                direction = -direction;
            }
            direction = unit(direction)?;
            let span = toward.length() * constraint.tangent_scale;
            let first_point = grid[base.0][base.1] + direction * (span / degree);
            accumulate(&mut sum, &mut weights, first, first_point);
            if constraint.continuity >= SurfaceContinuityLevel::G2 && count >= 6 {
                let curvature = boundary.cross_boundary_curvature * (span * span);
                let second_point = curvature / (degree * (degree - 1.0)) - grid[base.0][base.1]
                    + first_point * 2.0;
                accumulate(&mut sum, &mut weights, second, second_point);
            }
        }
    }
    for u in 1..count - 1 {
        for v in 1..count - 1 {
            if weights[u][v] > 0 {
                grid[u][v] = sum[u][v] / weights[u][v] as f32;
            }
        }
    }
    Ok(())
}

fn indices(side: usize, index: usize, count: usize) -> ConstraintIndices {
    match side {
        0 => ConstraintIndices {
            base: (index, 0),
            opposite: (index, count - 1),
            first: (index, 1),
            second: (index, 2),
        },
        1 => ConstraintIndices {
            base: (count - 1, index),
            opposite: (0, index),
            first: (count - 2, index),
            second: (count - 3, index),
        },
        2 => ConstraintIndices {
            base: (index, count - 1),
            opposite: (index, 0),
            first: (index, count - 2),
            second: (index, count - 3),
        },
        _ => ConstraintIndices {
            base: (0, index),
            opposite: (count - 1, index),
            first: (1, index),
            second: (2, index),
        },
    }
}

fn accumulate(
    sum: &mut [Vec<XYZ<f32>>],
    weights: &mut [Vec<u8>],
    index: (usize, usize),
    value: XYZ<f32>,
) {
    sum[index.0][index.1] += value;
    weights[index.0][index.1] += 1;
}
fn bezier_knots(count: usize) -> Vec<f32> {
    let mut knots = vec![0.0; count];
    knots.extend(vec![1.0; count]);
    knots
}
fn binomial(n: usize, k: usize) -> f32 {
    let k = k.min(n - k);
    (1..=k).fold(1.0, |value, index| {
        value * (n - k + index) as f32 / index as f32
    })
}
fn endpoint_choice(target: XYZ<f32>, values: &[SurfaceBoundaryDifferential]) -> bool {
    (target - values[0].point).length() > (target - values[values.len() - 1].point).length()
}
fn reverse(values: &mut [SurfaceBoundaryDifferential]) {
    values.reverse();
    for value in values {
        value.boundary_tangent = -value.boundary_tangent;
    }
}
fn average_corner(
    first: &mut SurfaceBoundaryDifferential,
    second: &mut SurfaceBoundaryDifferential,
) {
    let point = (first.point + second.point) * 0.5;
    first.point = point;
    second.point = point;
}
fn aligned_blend(a: XYZ<f32>, mut b: XYZ<f32>, t: f32) -> XYZ<f32> {
    if a.dot(b) < 0.0 {
        b = -b;
    }
    a + (b - a) * t
}
fn unit(value: XYZ<f32>) -> Result<XYZ<f32>, BoundarySurfaceError> {
    let length = value.length();
    if length.is_finite() && length > f32::EPSILON {
        Ok(value / length)
    } else {
        Err(BoundarySurfaceError::InvalidBoundary)
    }
}

fn validate(
    definition: &BoundarySurfaceDefinition,
    options: BoundarySurfaceOptions,
) -> Result<(), BoundarySurfaceError> {
    let boundaries = [
        &definition.bottom,
        &definition.right,
        &definition.top,
        &definition.left,
    ];
    if options.control_count < 4
        || options.control_count > 8
        || !options.corner_tolerance.is_finite()
        || options.corner_tolerance <= 0.0
        || !options.pivot_tolerance.is_finite()
        || options.pivot_tolerance <= 0.0
        || options.verification.minimum_samples < 2
        || options.verification.maximum_samples < options.verification.minimum_samples
    {
        return Err(BoundarySurfaceError::InvalidOptions);
    }
    if boundaries.iter().any(|item| {
        item.trace.closed
            || item.trace.samples.len() < 2
            || !item.tangent_scale.is_finite()
            || item.tangent_scale <= 0.0
            || item.continuity == SurfaceContinuityLevel::Discontinuous
    }) {
        return Err(BoundarySurfaceError::InvalidBoundary);
    }
    if options.control_count < 6
        && boundaries
            .iter()
            .any(|item| item.continuity >= SurfaceContinuityLevel::G2)
    {
        return Err(BoundarySurfaceError::InsufficientDegree);
    }
    Ok(())
}
