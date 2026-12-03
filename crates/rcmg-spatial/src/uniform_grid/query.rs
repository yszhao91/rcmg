use alloc::{
    collections::{BTreeMap, BTreeSet},
    vec::Vec,
};
use rcmg_core::XYZ;
use rcmg_geometry::AABB;

use super::{GridCellKey, UniformGridError, UniformGridOptions};

pub(crate) fn aabb<'a, I: Ord>(
    cells: &'a BTreeMap<GridCellKey, Vec<I>>,
    entries: &'a BTreeMap<I, AABB>,
    bounds: &AABB,
    options: UniformGridOptions,
) -> Result<Vec<&'a I>, UniformGridError> {
    validate_bounds(bounds)?;
    collect(cells, entries, bounds, options, |entry| {
        entry.intersects(bounds)
    })
}

pub(crate) fn sphere<'a, I: Ord>(
    cells: &'a BTreeMap<GridCellKey, Vec<I>>,
    entries: &'a BTreeMap<I, AABB>,
    center: XYZ<f32>,
    radius: f32,
    options: UniformGridOptions,
) -> Result<Vec<&'a I>, UniformGridError> {
    if !point_is_finite(center) || !radius.is_finite() || radius < 0.0 {
        return Err(UniformGridError::InvalidBounds);
    }
    let extent = XYZ::splat(radius);
    let bounds = AABB::from_min_max(center - extent, center + extent);
    validate_bounds(&bounds)?;
    let radius_squared = radius * radius;
    collect(cells, entries, &bounds, options, |entry| {
        point_aabb_distance_squared(center, entry) <= radius_squared
    })
}

pub(crate) fn ray<'a, I: Ord>(
    cells: &'a BTreeMap<GridCellKey, Vec<I>>,
    entries: &'a BTreeMap<I, AABB>,
    origin: XYZ<f32>,
    direction: XYZ<f32>,
    max_distance: f32,
    options: UniformGridOptions,
) -> Result<Vec<&'a I>, UniformGridError> {
    if !point_is_finite(origin)
        || !point_is_finite(direction)
        || !max_distance.is_finite()
        || max_distance < 0.0
    {
        return Err(UniformGridError::InvalidBounds);
    }
    let end = origin + direction * max_distance;
    let bounds = AABB::from_min_max(origin.min(end), origin.max(end));
    validate_bounds(&bounds)?;
    collect(cells, entries, &bounds, options, |entry| {
        ray_aabb_distance(origin, direction, entry).is_some_and(|value| value <= max_distance)
    })
}

fn collect<'a, I: Ord>(
    cells: &'a BTreeMap<GridCellKey, Vec<I>>,
    entries: &'a BTreeMap<I, AABB>,
    search_bounds: &AABB,
    options: UniformGridOptions,
    mut predicate: impl FnMut(&AABB) -> bool,
) -> Result<Vec<&'a I>, UniformGridError> {
    let keys = cell_keys_for_bounds(search_bounds, options, true)?;
    let mut candidates = BTreeSet::new();
    for key in keys {
        if let Some(ids) = cells.get(&key) {
            candidates.extend(ids);
        }
    }
    Ok(candidates
        .into_iter()
        .filter(|id| predicate(&entries[*id]))
        .collect())
}

pub(crate) fn cell_keys_for_bounds(
    bounds: &AABB,
    options: UniformGridOptions,
    query: bool,
) -> Result<Vec<GridCellKey>, UniformGridError> {
    let minimum = cell_key(bounds.min, options);
    let maximum = cell_key(bounds.max, options);
    let x_count = i64::from(maximum.x) - i64::from(minimum.x) + 1;
    let y_count = i64::from(maximum.y) - i64::from(minimum.y) + 1;
    let z_count = i64::from(maximum.z) - i64::from(minimum.z) + 1;
    let count = x_count
        .checked_mul(y_count)
        .and_then(|value| value.checked_mul(z_count))
        .and_then(|value| usize::try_from(value).ok());
    let budget = if query {
        options.max_cells_per_query
    } else {
        options.max_cells_per_entry
    };
    if count.is_none_or(|value| value > budget) {
        return Err(if query {
            UniformGridError::QueryCellBudgetExceeded
        } else {
            UniformGridError::EntryCellBudgetExceeded
        });
    }
    let mut keys = Vec::with_capacity(count.unwrap_or(0));
    for z in minimum.z..=maximum.z {
        for y in minimum.y..=maximum.y {
            for x in minimum.x..=maximum.x {
                keys.push(GridCellKey { x, y, z });
            }
        }
    }
    Ok(keys)
}

pub(crate) fn validate_bounds(bounds: &AABB) -> Result<(), UniformGridError> {
    let valid = [
        bounds.min.x,
        bounds.min.y,
        bounds.min.z,
        bounds.max.x,
        bounds.max.y,
        bounds.max.z,
    ]
    .into_iter()
    .all(f32::is_finite)
        && bounds.min.x <= bounds.max.x
        && bounds.min.y <= bounds.max.y
        && bounds.min.z <= bounds.max.z;
    valid.then_some(()).ok_or(UniformGridError::InvalidBounds)
}

fn cell_key(point: XYZ<f32>, options: UniformGridOptions) -> GridCellKey {
    let relative = (point - options.origin) / options.cell_size;
    GridCellKey {
        x: relative.x.floor() as i32,
        y: relative.y.floor() as i32,
        z: relative.z.floor() as i32,
    }
}

fn point_aabb_distance_squared(point: XYZ<f32>, bounds: &AABB) -> f32 {
    let clamped = point.max(bounds.min).min(bounds.max);
    point.distance_squared(clamped)
}

fn point_is_finite(point: XYZ<f32>) -> bool {
    point.x.is_finite() && point.y.is_finite() && point.z.is_finite()
}

fn ray_aabb_distance(origin: XYZ<f32>, direction: XYZ<f32>, bounds: &AABB) -> Option<f32> {
    let mut near = 0.0f32;
    let mut far = f32::INFINITY;
    for (origin_axis, direction_axis, minimum, maximum) in [
        (origin.x, direction.x, bounds.min.x, bounds.max.x),
        (origin.y, direction.y, bounds.min.y, bounds.max.y),
        (origin.z, direction.z, bounds.min.z, bounds.max.z),
    ] {
        if direction_axis.abs() <= f32::EPSILON {
            if origin_axis < minimum || origin_axis > maximum {
                return None;
            }
            continue;
        }
        let inverse = direction_axis.recip();
        let first = (minimum - origin_axis) * inverse;
        let second = (maximum - origin_axis) * inverse;
        near = near.max(first.min(second));
        far = far.min(first.max(second));
        if near > far {
            return None;
        }
    }
    (far >= 0.0).then_some(near)
}
