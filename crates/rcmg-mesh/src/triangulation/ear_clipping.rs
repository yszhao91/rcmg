//! 弱简单孔桥轮廓的认证耳切与对角线恢复。

use super::control::{PolygonWorkError, charge};
use alloc::vec::Vec;

#[path = "ear_spikes.rs"]
mod spikes;
use super::ear_wedge as wedge;

use super::{PlanarPolygonVertex, PolygonTriangulationError, map_winding_error, orientation};

pub(super) fn triangulate<T: Clone, E>(
    vertices: &[PlanarPolygonVertex<T>],
    allow_strict_convex: bool,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<[T; 3]>, PolygonWorkError<E>> {
    charge(work, vertices.len().saturating_sub(2))?;
    let mut output = Vec::with_capacity(vertices.len().saturating_sub(2));
    // 三角/四边保留原小输入路径；孔桥轮廓不进入严格凸认证。
    if allow_strict_convex
        && vertices.len() >= 5
        && super::strict_convex::certify(vertices, work, orientation)?
    {
        let last = vertices.len() - 1;
        for first in 0..vertices.len() - 3 {
            emit_triangle(vertices, [last, first, first + 1], &mut output, work)?;
        }
        emit_triangle(vertices, [last - 2, last - 1, last], &mut output, work)?;
        return Ok(output);
    }
    charge(work, vertices.len())?;
    let polygon = (0..vertices.len()).collect::<Vec<_>>();
    clip_polygon(vertices, polygon, &mut output, 0, work)?;
    Ok(output)
}

fn clip_polygon<T: Clone, E>(
    vertices: &[PlanarPolygonVertex<T>],
    mut polygon: Vec<usize>,
    output: &mut Vec<[T; 3]>,
    depth: usize,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), PolygonWorkError<E>> {
    charge(work, 1)?;
    loop {
        // 孔桥/共点环剪切后可能只余零材料回折；须在候选耳前按原顺序精确约去。
        let peeled = spikes::peel(vertices, &mut polygon, work)?;
        if polygon.len() < 3 && peeled {
            return Ok(());
        }
        if polygon.len() <= 3 {
            break;
        }
        if let Some((cursor, triangle)) = find_ear(vertices, &polygon, work)? {
            emit_triangle(vertices, triangle, output, work)?;
            charge(work, polygon.len() - cursor - 1)?;
            polygon.remove(cursor);
            continue;
        }
        return split_and_clip(vertices, &polygon, output, depth, work);
    }
    let indices: [usize; 3] = polygon
        .try_into()
        .map_err(|_| PolygonTriangulationError::InvalidPolygon)?;
    charge(work, 1)?;
    let direction = orientation(
        vertices[indices[0]].point,
        vertices[indices[1]].point,
        vertices[indices[2]].point,
    )?;
    if direction <= 0 {
        return Err(PolygonTriangulationError::InvalidPolygon.into());
    }
    emit_triangle(vertices, indices, output, work)
}

// 已认证的索引和原耳切共同使用唯一计费/克隆原语，不复制payload输出实现。
fn emit_triangle<T: Clone, E>(
    vertices: &[PlanarPolygonVertex<T>],
    indices: [usize; 3],
    output: &mut Vec<[T; 3]>,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), PolygonWorkError<E>> {
    charge(work, 3)?;
    output.push(indices.map(|index| vertices[index].payload.clone()));
    Ok(())
}

fn find_ear<T, E>(
    vertices: &[PlanarPolygonVertex<T>],
    polygon: &[usize],
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Option<(usize, [usize; 3])>, PolygonWorkError<E>> {
    for cursor in 0..polygon.len() {
        charge(work, 1)?;
        let triangle = [
            polygon[(cursor + polygon.len() - 1) % polygon.len()],
            polygon[cursor],
            polygon[(cursor + 1) % polygon.len()],
        ];
        charge(work, 1)?;
        if orientation(
            vertices[triangle[0]].point,
            vertices[triangle[1]].point,
            vertices[triangle[2]].point,
        )? <= 0
        {
            continue;
        }
        let previous = (cursor + polygon.len() - 1) % polygon.len();
        let next = (cursor + 1) % polygon.len();
        if !wedge::contains(vertices, polygon, previous, next, work)?
            || !wedge::contains(vertices, polygon, next, previous, work)?
        {
            continue;
        }
        let corners = triangle.map(|index| vertices[index].point);
        let bounds = candidate_bounds(corners);
        let mut blocked = false;
        for point in polygon.iter().copied() {
            charge(work, 1)?;
            // 包围盒外不可能阻塞此耳；剩余候选仍用原认证谓词，保持耳次序和payload。
            if !possibly_inside_bounds(vertices[point].point, bounds) {
                continue;
            }
            // 只豁免真实同坐标的桥复制角点；不同近点仍须阻挡跨耳，保留正短边。
            if triangle.contains(&point) || corners.contains(&vertices[point].point) {
                continue;
            }
            charge(work, 3)?;
            if inside_triangle(vertices[point].point, corners)? {
                blocked = true;
                break;
            }
        }
        if !blocked {
            return Ok(Some((cursor, triangle)));
        }
    }
    Ok(None)
}

fn split_and_clip<T: Clone, E>(
    vertices: &[PlanarPolygonVertex<T>],
    polygon: &[usize],
    output: &mut Vec<[T; 3]>,
    depth: usize,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<(), PolygonWorkError<E>> {
    charge(work, 1)?;
    if depth >= vertices.len() {
        return Err(PolygonTriangulationError::InvalidPolygon.into());
    }
    for first in 0..polygon.len() {
        charge(work, 1)?;
        for second in first + 2..polygon.len() {
            charge(work, 1)?;
            if !valid_diagonal(vertices, polygon, first, second, work)? {
                continue;
            }
            charge(work, polygon[first..=second].len())?;
            let left = polygon[first..=second].to_vec();
            charge(work, polygon[second..].len())?;
            let mut right = polygon[second..].to_vec();
            charge(work, polygon[..=first].len())?;
            right.extend_from_slice(&polygon[..=first]);
            let checkpoint = output.len();
            let result = clip_polygon(vertices, left, output, depth + 1, work)
                .and_then(|()| clip_polygon(vertices, right, output, depth + 1, work));
            match result {
                Ok(()) => return Ok(()),
                Err(error @ PolygonWorkError::Stopped(_)) => return Err(error),
                Err(
                    error @ PolygonWorkError::Geometry(
                        PolygonTriangulationError::NumericalFailure
                        | PolygonTriangulationError::NonFiniteInput,
                    ),
                ) => return Err(error),
                Err(PolygonWorkError::Geometry(_)) => {
                    charge(work, output.len() - checkpoint)?;
                    output.truncate(checkpoint);
                }
            }
        }
    }
    Err(PolygonTriangulationError::InvalidPolygon.into())
}

fn valid_diagonal<T, E>(
    vertices: &[PlanarPolygonVertex<T>],
    polygon: &[usize],
    first: usize,
    second: usize,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<bool, PolygonWorkError<E>> {
    charge(work, 1)?;
    if first == 0 && second + 1 == polygon.len() {
        return Ok(false);
    }
    if !wedge::contains(vertices, polygon, first, second, work)?
        || !wedge::contains(vertices, polygon, second, first, work)?
    {
        return Ok(false);
    }
    let endpoints = [
        vertices[polygon[first]].point,
        vertices[polygon[second]].point,
    ];
    // 对角线同一性也只认精确共同点；长度预算不能把正短连接冒充零连接。
    if endpoints[0] == endpoints[1] {
        return Ok(false);
    }
    for cursor in 0..polygon.len() {
        charge(work, 1)?;
        let next = (cursor + 1) % polygon.len();
        let edge = [
            vertices[polygon[cursor]].point,
            vertices[polygon[next]].point,
        ];
        charge(work, 4)?;
        if super::predicates::bridge_conflicts_with_edge(
            endpoints[0],
            endpoints[1],
            edge[0],
            edge[1],
            0.0,
        )? {
            return Ok(false);
        }
    }
    let midpoint = [
        (endpoints[0][0] + endpoints[1][0]) * 0.5,
        (endpoints[0][1] + endpoints[1][1]) * 0.5,
    ];
    charge(work, polygon.len())?;
    Ok(point_in_indexed_polygon(midpoint, vertices, polygon)?)
}

fn point_in_indexed_polygon<T>(
    point: [f64; 2],
    vertices: &[PlanarPolygonVertex<T>],
    polygon: &[usize],
) -> Result<bool, PolygonTriangulationError> {
    rcmg_geometry::winding_number(point, polygon.iter().map(|index| vertices[*index].point))
        .map(|result| result.count > 0)
        .map_err(map_winding_error)
}

fn inside_triangle(
    point: [f64; 2],
    corners: [[f64; 2]; 3],
) -> Result<bool, PolygonTriangulationError> {
    // 非角点即使只落在耳的边上，也不能被本次剪切跨过；桥复制角点由调用者排除。
    Ok(orientation(corners[0], corners[1], point)? >= 0
        && orientation(corners[1], corners[2], point)? >= 0
        && orientation(corners[2], corners[0], point)? >= 0)
}

fn candidate_bounds(corners: [[f64; 2]; 3]) -> [[f64; 2]; 2] {
    [
        [
            corners[0][0].min(corners[1][0]).min(corners[2][0]),
            corners[0][1].min(corners[1][1]).min(corners[2][1]),
        ],
        [
            corners[0][0].max(corners[1][0]).max(corners[2][0]),
            corners[0][1].max(corners[1][1]).max(corners[2][1]),
        ],
    ]
}
fn possibly_inside_bounds(point: [f64; 2], bounds: [[f64; 2]; 2]) -> bool {
    // 非有限值不能被广相过滤藏掉；交回原验证报错。等于边界也继续认证。
    point.iter().any(|v| !v.is_finite())
        || (0..2).all(|axis| point[axis] >= bounds[0][axis] && point[axis] <= bounds[1][axis])
}

#[cfg(test)]
#[path = "ear_bounds_tests.rs"]
mod bounds_tests;

#[cfg(test)]
#[path = "work_recovery_tests.rs"]
mod work_recovery_tests;

#[cfg(test)]
#[path = "ear_spikes_tests.rs"]
mod spikes_tests;

#[cfg(test)]
#[path = "ear_identity_tests.rs"]
mod identity_tests;
