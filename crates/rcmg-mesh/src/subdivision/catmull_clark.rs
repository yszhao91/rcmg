//! 单一Catmull–Clark内核；每级构建邻接，按局部邻域计算而非逐边扫描全网格。
mod attributes;
mod contract;
mod step;
mod topology;
use CatmullClarkBudget::*;
pub use attributes::{
    CatmullClarkAttributeBudget, CatmullClarkAttributeError, CatmullClarkAttributeLimits,
    CatmullClarkAttributedResult, CatmullClarkAttributes, subdivide_catmull_clark_with_attributes,
};
pub use contract::*;

#[cfg(test)]
mod tests;

/// 对定向二流形多边形网格执行有界位置/拓扑细分。
///
/// 边界边取中点，边界顶点采用3/4、1/8、1/8权重；内部使用经典
/// Catmull–Clark规则。保留孤立点。不提供crease、UV、极限曲面或自交检查。
/// 每一级先预测顶点、面及面角总量，再分配结果。
///
/// ```
/// use rcmg_mesh::{IndexedPolygonMesh, CatmullClarkOptions, subdivide_catmull_clark};
/// let input = IndexedPolygonMesh { vertices: vec![[0.,0.,0.],[1.,0.,0.],[0.,1.,0.]], faces: vec![vec![0,1,2]] };
/// let result = subdivide_catmull_clark(&input, CatmullClarkOptions { iterations: 1 }, Default::default())?;
/// assert_eq!(result.mesh.faces.len(), 3);
/// # Ok::<(), rcmg_mesh::CatmullClarkError>(())
/// ```
pub fn subdivide_catmull_clark(
    mesh: &IndexedPolygonMesh,
    options: CatmullClarkOptions,
    limits: CatmullClarkLimits,
) -> Result<CatmullClarkResult, CatmullClarkError> {
    validate_input(mesh, options, limits)?;
    let mut output = mesh.clone();
    let mut topology = topology::build(&output)?;
    for iteration in 0..options.iterations {
        let corners = corner_count(&output.faces)?;
        let vertices = output
            .vertices
            .len()
            .checked_add(output.faces.len())
            .and_then(|value| value.checked_add(topology.edges.len()))
            .ok_or(CatmullClarkError::SizeOverflow)?;
        check(OutputVertices, vertices, limits.max_output_vertices)?;
        check(OutputFaces, corners, limits.max_output_faces)?;
        check(
            OutputCorners,
            corners
                .checked_mul(4)
                .ok_or(CatmullClarkError::SizeOverflow)?,
            limits.max_output_corners,
        )?;
        output = step::subdivide(&output, &topology, vertices, corners)?;
        // 新拓扑按已认证的一环构造；最后一级只需验证几何，避免再分配整套邻接。
        // 中间级仍重建邻接，供下一轮权重使用。有限坐标由step逐点检查。
        for (face, ring) in output.faces.iter().enumerate() {
            topology::validate_area(&output, ring, face)?;
        }
        if iteration + 1 < options.iterations {
            topology = topology::build(&output)?;
        }
    }
    Ok(CatmullClarkResult {
        report: CatmullClarkReport {
            input_vertices: mesh.vertices.len(),
            input_faces: mesh.faces.len(),
            output_vertices: output.vertices.len(),
            output_faces: output.faces.len(),
            iterations: options.iterations,
        },
        mesh: output,
    })
}

fn validate_input(
    mesh: &IndexedPolygonMesh,
    options: CatmullClarkOptions,
    limits: CatmullClarkLimits,
) -> Result<(), CatmullClarkError> {
    if [
        limits.max_input_vertices,
        limits.max_input_faces,
        limits.max_input_corners,
        limits.max_output_vertices,
        limits.max_output_faces,
        limits.max_output_corners,
        limits.max_iterations,
    ]
    .contains(&0)
    {
        return Err(CatmullClarkError::InvalidLimits);
    }
    if options.iterations == 0 || options.iterations > limits.max_iterations {
        return Err(CatmullClarkError::InvalidIterations);
    }
    check(
        InputVertices,
        mesh.vertices.len(),
        limits.max_input_vertices,
    )?;
    check(InputFaces, mesh.faces.len(), limits.max_input_faces)?;
    check(
        InputCorners,
        corner_count(&mesh.faces)?,
        limits.max_input_corners,
    )
}

fn check(
    resource: CatmullClarkBudget,
    requested: usize,
    maximum: usize,
) -> Result<(), CatmullClarkError> {
    if requested > maximum {
        Err(CatmullClarkError::BudgetExceeded {
            resource,
            requested,
            maximum,
        })
    } else {
        Ok(())
    }
}

fn corner_count(faces: &[alloc::vec::Vec<usize>]) -> Result<usize, CatmullClarkError> {
    faces.iter().try_fold(0usize, |sum, face| {
        sum.checked_add(face.len())
            .ok_or(CatmullClarkError::SizeOverflow)
    })
}

// 只供原无预算Rust入口兼容；CLI和新调用方必须使用显式资源上限。
pub(super) fn legacy_limits() -> CatmullClarkLimits {
    CatmullClarkLimits {
        max_input_vertices: usize::MAX,
        max_input_faces: usize::MAX,
        max_input_corners: usize::MAX,
        max_output_vertices: usize::MAX,
        max_output_faces: usize::MAX,
        max_output_corners: usize::MAX,
        max_iterations: 1,
    }
}
