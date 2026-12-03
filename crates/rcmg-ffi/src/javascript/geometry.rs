//! 外部数组到原公共数据合同的薄适配；本模块不实现距离或三角化正文。
use rcmg_core::XYZ;
use rcmg_geometry::segment_pair::closest_segment_pair_checked;
use rcmg_mesh::{
    PlanarPolygonVertex, PolygonTriangulationOptions, triangulate_planar_polygon_with_work,
};
use rcmg_scalar::Tolerance;

pub(super) fn segment_closest_pair(
    endpoints: &[f64],
    tolerance: &[f64],
) -> Result<Vec<f64>, String> {
    let values: &[f64; 12] = endpoints
        .try_into()
        .map_err(|_| "ExpectedFourXyzEndpoints")?;
    let tol: &[f64; 4] = tolerance.try_into().map_err(|_| "ExpectedFourTolerances")?;
    let tolerance = Tolerance::new(tol[0], tol[1], tol[2], tol[3])
        .map_err(|error| format!("Tolerance.{error:?}"))?;
    let point = |index| XYZ::new(values[index], values[index + 1], values[index + 2]);
    let result = closest_segment_pair_checked(point(0), point(3), point(6), point(9), tolerance)
        .map_err(|error| format!("SegmentPair.{error:?}"))?;
    let [a, b] = result.pair.points;
    Ok(vec![
        result.pair.parameters[0],
        result.pair.parameters[1],
        a.x,
        a.y,
        a.z,
        b.x,
        b.y,
        b.z,
        result.minimum_squared_distance.lower(),
        result.minimum_squared_distance.upper(),
        result.point_coordinate_error,
    ])
}

pub(super) fn triangulate_polygon(
    coordinates: &[f64],
    ring_ends: &[u32],
    distance_tolerance: f64,
    max_work: u32,
) -> Result<Vec<u32>, String> {
    if !coordinates.len().is_multiple_of(2) || ring_ends.is_empty() {
        return Err("InvalidRingLayout".into());
    }
    let count = u32::try_from(coordinates.len() / 2).map_err(|_| "Capacity")?;
    if ring_ends.last().copied() != Some(count)
        || ring_ends
            .iter()
            .scan(0, |previous, &end| {
                let valid = end > *previous && end <= count;
                *previous = end;
                Some(valid)
            })
            .any(|valid| !valid)
    {
        return Err("InvalidRingLayout".into());
    }
    let mut remaining = max_work as usize;
    let mut work = |amount| {
        remaining = remaining.checked_sub(amount).ok_or("WorkBudgetExceeded")?;
        Ok::<_, &'static str>(())
    };
    // 在新数组分配前记账；JS→WASM 的传输副本不属于算法内存/工作预算。
    work(coordinates.len()).map_err(str::to_owned)?;
    work(ring_ends.len()).map_err(str::to_owned)?;
    let mut rings = Vec::new();
    rings
        .try_reserve_exact(ring_ends.len())
        .map_err(|_| "Allocation")?;
    let mut start = 0;
    for &end in ring_ends {
        let mut ring = Vec::new();
        ring.try_reserve_exact((end - start) as usize)
            .map_err(|_| "Allocation")?;
        for index in start..end {
            let offset = 2 * index as usize;
            ring.push(PlanarPolygonVertex {
                point: [coordinates[offset], coordinates[offset + 1]],
                payload: index,
            });
        }
        rings.push(ring);
        start = end;
    }
    let triangles = triangulate_planar_polygon_with_work(
        &rings[0],
        &rings[1..],
        PolygonTriangulationOptions { distance_tolerance },
        &mut work,
    )
    .map_err(|error| format!("Polygon.{error:?}"))?;
    let output_len = triangles.len().checked_mul(3).ok_or("Capacity")?;
    work(output_len).map_err(str::to_owned)?;
    let mut indices = Vec::new();
    indices
        .try_reserve_exact(output_len)
        .map_err(|_| "Allocation")?;
    for triangle in triangles {
        indices.extend_from_slice(&triangle);
    }
    Ok(indices)
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
