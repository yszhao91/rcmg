//! 先验证完整借入数据，任何失败都不暴露半个网格。
use super::{IsosurfaceError as Error, IsosurfaceOptions, ScalarGrid};

pub(super) fn validate(grid: ScalarGrid<'_>, options: IsosurfaceOptions) -> Result<(), Error> {
    let dimensions = grid.dimensions;
    if dimensions.iter().any(|&n| n < 2) {
        return Err(Error::InvalidDimensions);
    }
    let count = dimensions
        .into_iter()
        .try_fold(1usize, usize::checked_mul)
        .ok_or(Error::InvalidDimensions)?;
    if count != grid.values.len() {
        return Err(Error::InvalidDimensions);
    }
    let cells = dimensions
        .into_iter()
        .map(|n| n - 1)
        .try_fold(1usize, usize::checked_mul)
        .ok_or(Error::Capacity)?;
    let cache = dimensions[0]
        .checked_mul(dimensions[1])
        .and_then(|n| n.checked_mul(8))
        .ok_or(Error::Capacity)?;
    if cells > options.limits.max_cells || cache > options.limits.max_cache_entries {
        return Err(Error::Capacity);
    }
    if !options.iso_level.is_finite() || grid.values.iter().any(|v| !v.is_finite()) {
        return Err(Error::NonFiniteValue);
    }
    for (axis, count) in dimensions.into_iter().enumerate() {
        let origin = options.origin[axis];
        let spacing = options.spacing[axis];
        if !origin.is_finite() || !spacing.is_finite() || spacing <= 0.0 {
            return Err(Error::InvalidCoordinates);
        }
        let mut previous = f32::NEG_INFINITY;
        for i in 0..count {
            let coordinate = (origin + spacing * i as f64) as f32;
            if !coordinate.is_finite() || coordinate <= previous {
                return Err(Error::InvalidCoordinates);
            }
            previous = coordinate;
        }
    }
    Ok(())
}
