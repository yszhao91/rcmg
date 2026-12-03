//! 带流形验证和显式工作预算的 Loop 三角网格细分。

mod contract;
mod step;
mod topology;

#[cfg(test)]
mod tests;

pub use contract::{
    LoopSubdivisionError, LoopSubdivisionLimits, LoopSubdivisionOptions, LoopSubdivisionReport,
    LoopSubdivisionResult,
};

use crate::simplification::IndexedTriangleMesh;
use topology::{LoopTopology, validate_topology};

/// 校验流形三角网格后执行 Loop 细分；每一级先估算输出规模再分配内存。
///
/// ```
/// use rcmg_mesh::{
///     IndexedTriangleMesh, LoopSubdivisionLimits, LoopSubdivisionOptions,
///     subdivide_loop_triangles,
/// };
///
/// let mesh = IndexedTriangleMesh {
///     vertices: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
///     triangles: vec![[0, 1, 2]],
/// };
/// let result = subdivide_loop_triangles(
///     &mesh,
///     LoopSubdivisionOptions { iterations: 1 },
///     LoopSubdivisionLimits::default(),
/// )?;
/// assert_eq!(result.mesh.triangles.len(), 4);
/// # Ok::<(), rcmg_mesh::LoopSubdivisionError>(())
/// ```
pub fn subdivide_loop_triangles(
    mesh: &IndexedTriangleMesh,
    options: LoopSubdivisionOptions,
    limits: LoopSubdivisionLimits,
) -> Result<LoopSubdivisionResult, LoopSubdivisionError> {
    validate_input_limits(mesh.vertices.len(), mesh.triangles.len(), limits)?;
    if options.iterations == 0 || options.iterations > limits.max_iterations {
        return Err(LoopSubdivisionError::InvalidIterations);
    }

    let input_vertices = mesh.vertices.len();
    let input_triangles = mesh.triangles.len();
    let mut output = mesh.clone();
    let mut topology = validate_topology(&output)?;
    for _ in 0..options.iterations {
        check_output_budget(&output, &topology, limits)?;
        output = step::subdivide_once(&output, &topology)?;
        topology = validate_topology(&output)?;
    }

    Ok(LoopSubdivisionResult {
        report: LoopSubdivisionReport {
            input_vertices,
            input_triangles,
            output_vertices: output.vertices.len(),
            output_triangles: output.triangles.len(),
            iterations: options.iterations,
        },
        mesh: output,
    })
}

pub(super) fn validate_input_limits(
    vertex_count: usize,
    triangle_count: usize,
    limits: LoopSubdivisionLimits,
) -> Result<(), LoopSubdivisionError> {
    validate_limits(limits)?;
    if vertex_count > limits.max_input_vertices {
        return Err(LoopSubdivisionError::InputVertexBudget {
            requested: vertex_count,
            maximum: limits.max_input_vertices,
        });
    }
    if triangle_count > limits.max_input_triangles {
        return Err(LoopSubdivisionError::InputTriangleBudget {
            requested: triangle_count,
            maximum: limits.max_input_triangles,
        });
    }
    Ok(())
}

fn validate_limits(limits: LoopSubdivisionLimits) -> Result<(), LoopSubdivisionError> {
    if limits.max_input_vertices == 0
        || limits.max_input_triangles == 0
        || limits.max_output_vertices == 0
        || limits.max_output_triangles == 0
        || limits.max_iterations == 0
    {
        return Err(LoopSubdivisionError::InvalidLimits);
    }
    Ok(())
}

fn check_output_budget(
    mesh: &IndexedTriangleMesh,
    topology: &LoopTopology,
    limits: LoopSubdivisionLimits,
) -> Result<(), LoopSubdivisionError> {
    let vertices = mesh
        .vertices
        .len()
        .checked_add(topology.edges.len())
        .ok_or(LoopSubdivisionError::SizeOverflow)?;
    let triangles = mesh
        .triangles
        .len()
        .checked_mul(4)
        .ok_or(LoopSubdivisionError::SizeOverflow)?;
    if vertices > limits.max_output_vertices {
        return Err(LoopSubdivisionError::OutputVertexBudget {
            requested: vertices,
            maximum: limits.max_output_vertices,
        });
    }
    if triangles > limits.max_output_triangles {
        return Err(LoopSubdivisionError::OutputTriangleBudget {
            requested: triangles,
            maximum: limits.max_output_triangles,
        });
    }
    Ok(())
}
