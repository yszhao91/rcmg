//! 布尔输出三角形的退化清理、去重和内部面抵消。

extern crate alloc;

use super::BooleanError;
use alloc::vec::Vec;
use rcmg_core::XYZ;
use rcmg_geometry::{Point3, TriangleNormalError, triangle_unit_normal_f32};
use rcmg_spatial::bsp_tree::Triangle;

#[derive(Debug, Clone, Copy, Default)]
pub(super) struct CleanupReport {
    pub removed_degenerate: usize,
    pub removed_duplicate: usize,
    pub removed_internal: usize,
}

pub(super) fn triangles(
    input: Vec<Triangle>,
    tolerance: f32,
) -> Result<(Vec<Triangle>, CleanupReport), BooleanError> {
    let mut output = Vec::<Triangle>::new();
    let mut report = CleanupReport::default();
    for triangle in input {
        let Some(triangle_normal) = normal(triangle)? else {
            report.removed_degenerate += 1;
            continue;
        };
        if let Some(index) = output
            .iter()
            .position(|existing| same_vertices(*existing, triangle, tolerance))
        {
            let existing_triangle_normal =
                normal(output[index])?.ok_or(BooleanError::NumericalError)?;
            if existing_triangle_normal.dot(triangle_normal) < 0.0 {
                output.remove(index);
                report.removed_internal += 2;
            } else {
                report.removed_duplicate += 1;
            }
            continue;
        }
        output.push(triangle);
    }
    Ok((output, report))
}

pub(super) fn valid_input(triangles: &[Triangle]) -> Result<(), BooleanError> {
    for triangle in triangles {
        if normal(*triangle)?.is_none() {
            return Err(BooleanError::InvalidGeometry);
        }
    }
    Ok(())
}

fn same_vertices(a: Triangle, b: Triangle, tolerance: f32) -> bool {
    let mut used = [false; 3];
    a.vertices.iter().all(|left| {
        let Some(index) = b.vertices.iter().enumerate().position(|(index, right)| {
            !used[index]
                && wide(*left).distance_squared(&wide(*right)) <= f64::from(tolerance).powi(2)
        }) else {
            return false;
        };
        used[index] = true;
        true
    })
}

fn normal(triangle: Triangle) -> Result<Option<XYZ<f64>>, BooleanError> {
    triangle_unit_normal_f32(triangle.vertices).map_err(|error| match error {
        TriangleNormalError::NonFiniteInput => BooleanError::InvalidGeometry,
        TriangleNormalError::NumericalRange => BooleanError::NumericalError,
    })
}

fn wide(point: XYZ<f32>) -> Point3<f64> {
    Point3::new(f64::from(point.x), f64::from(point.y), f64::from(point.z))
}
