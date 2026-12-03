//! 对称四维平面二次型及最优折叠位置。

use alloc::{vec, vec::Vec};

pub(super) type Point = [f64; 3];
pub(super) type Quadric = [f64; 10];

pub(super) fn build(
    points: &[Point],
    triangles: &[[usize; 3]],
    features: &super::topology::FeatureTopology,
) -> Vec<Quadric> {
    let mut output = vec![[0.0; 10]; points.len()];
    for triangle in triangles {
        if let Some(plane) = face_plane(
            points[triangle[0]],
            points[triangle[1]],
            points[triangle[2]],
        ) {
            let value = outer(plane);
            for index in triangle {
                output[*index] = add(output[*index], value);
            }
        }
    }
    for edge in &features.protected_edges {
        let Some(faces) = features.incidences.get(edge) else {
            continue;
        };
        let Some(direction) = unit(sub(points[edge.1], points[edge.0])) else {
            continue;
        };
        for face in faces {
            let triangle = triangles[*face];
            let Some(normal) = normal(
                points[triangle[0]],
                points[triangle[1]],
                points[triangle[2]],
            ) else {
                continue;
            };
            let Some(side) = unit(cross(direction, normal)) else {
                continue;
            };
            let constraint = scale(
                outer([side[0], side[1], side[2], -dot(side, points[edge.0])]),
                100.0,
            );
            output[edge.0] = add(output[edge.0], constraint);
            output[edge.1] = add(output[edge.1], constraint);
        }
    }
    output
}

pub(super) fn optimal(value: Quadric, a: Point, b: Point) -> Point {
    let matrix = [
        [value[0], value[1], value[2]],
        [value[1], value[4], value[5]],
        [value[2], value[5], value[7]],
    ];
    let midpoint = [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ];
    let mut candidates = vec![a, b, midpoint];
    if let Some(point) = solve3(matrix, [-value[3], -value[6], -value[8]]) {
        candidates.push(point);
    }
    candidates
        .into_iter()
        .min_by(|left, right| evaluate(value, *left).total_cmp(&evaluate(value, *right)))
        .unwrap_or(midpoint)
}

pub(super) fn evaluate(q: Quadric, p: Point) -> f64 {
    let v = [p[0], p[1], p[2], 1.0];
    q[0] * v[0] * v[0]
        + 2.0 * q[1] * v[0] * v[1]
        + 2.0 * q[2] * v[0] * v[2]
        + 2.0 * q[3] * v[0]
        + q[4] * v[1] * v[1]
        + 2.0 * q[5] * v[1] * v[2]
        + 2.0 * q[6] * v[1]
        + q[7] * v[2] * v[2]
        + 2.0 * q[8] * v[2]
        + q[9]
}
pub(super) fn add(a: Quadric, b: Quadric) -> Quadric {
    let mut result = [0.0; 10];
    for (index, item) in result.iter_mut().enumerate() {
        *item = a[index] + b[index];
    }
    result
}
pub(super) fn normal(a: Point, b: Point, c: Point) -> Option<Point> {
    unit(cross(sub(b, a), sub(c, a)))
}
pub(super) fn sub(a: Point, b: Point) -> Point {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(super) fn dot(a: Point, b: Point) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(super) fn cross(a: Point, b: Point) -> Point {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
pub(super) fn unit(value: Point) -> Option<Point> {
    let length = dot(value, value).sqrt();
    (length > 1.0e-14).then(|| [value[0] / length, value[1] / length, value[2] / length])
}
pub(super) fn distance2(a: Point, b: Point) -> f64 {
    dot(sub(a, b), sub(a, b))
}
fn face_plane(a: Point, b: Point, c: Point) -> Option<[f64; 4]> {
    let n = normal(a, b, c)?;
    Some([n[0], n[1], n[2], -dot(n, a)])
}
fn outer(p: [f64; 4]) -> Quadric {
    [
        p[0] * p[0],
        p[0] * p[1],
        p[0] * p[2],
        p[0] * p[3],
        p[1] * p[1],
        p[1] * p[2],
        p[1] * p[3],
        p[2] * p[2],
        p[2] * p[3],
        p[3] * p[3],
    ]
}
fn scale(mut q: Quadric, factor: f64) -> Quadric {
    for value in &mut q {
        *value *= factor;
    }
    q
}
fn solve3(mut matrix: [[f64; 3]; 3], mut value: [f64; 3]) -> Option<Point> {
    for column in 0..3 {
        let pivot = (column..3).max_by(|left, right| {
            matrix[*left][column]
                .abs()
                .total_cmp(&matrix[*right][column].abs())
        })?;
        if matrix[pivot][column].abs() <= 1.0e-12 {
            return None;
        }
        matrix.swap(column, pivot);
        value.swap(column, pivot);
        let divisor = matrix[column][column];
        for item in matrix[column].iter_mut().skip(column) {
            *item /= divisor;
        }
        value[column] /= divisor;
        let pivot_row = matrix[column];
        for row in 0..3 {
            if row == column {
                continue;
            }
            let factor = matrix[row][column];
            for (item, pivot_item) in matrix[row].iter_mut().zip(pivot_row.iter()).skip(column) {
                *item -= factor * *pivot_item;
            }
            value[row] -= factor * value[column];
        }
    }
    Some(value)
}
