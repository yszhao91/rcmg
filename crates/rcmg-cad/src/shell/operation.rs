//! 网格抽壳装配流程。

use alloc::vec::Vec;
use rcmg_core::{FloatScalar, XYZ};

use super::model::{CornerType, ShellError, ShellParams, ShellResult};
use super::normals::offset_directions;
use super::topology::{ShellTopology, side_faces};

/// 对三角网格执行单侧或双侧抽壳。
pub fn shell<T: FloatScalar>(
    vertices: &[XYZ<T>],
    faces: &[[usize; 3]],
    params: &ShellParams<T>,
) -> Result<ShellResult<T>, ShellError> {
    params.validate(faces.len())?;
    let topology = ShellTopology::analyze(vertices.len(), faces, &params.faces_to_remove)?;
    let directions = offset_directions(vertices, &topology.retained_faces, params.corner_type)?;
    let offset = if params.two_sided {
        params.thickness / (T::ONE + T::ONE)
    } else {
        params.thickness
    };

    let outer_vertices = vertices
        .iter()
        .zip(&directions)
        .map(|(vertex, direction)| {
            if params.two_sided { *vertex + *direction * offset } else { *vertex }
        })
        .collect::<Vec<_>>();
    let inner_vertices = vertices
        .iter()
        .zip(&directions)
        .map(|(vertex, direction)| *vertex - *direction * offset)
        .collect::<Vec<_>>();
    let side_faces = side_faces(&topology.boundary_edges, vertices.len());

    Ok(ShellResult {
        outer_vertices,
        inner_vertices,
        outer_faces: topology.retained_faces,
        inner_faces: topology.inner_faces,
        side_faces,
    })
}

/// 使用尖角单侧策略对封闭实体网格执行抽壳。
pub fn shell_solid<T: FloatScalar>(
    vertices: &[XYZ<T>],
    faces: &[[usize; 3]],
    thickness: T,
    faces_to_remove: &[usize],
) -> Result<ShellResult<T>, ShellError> {
    shell(
        vertices,
        faces,
        &ShellParams {
            thickness,
            faces_to_remove: faces_to_remove.to_vec(),
            two_sided: false,
            corner_type: CornerType::Sharp,
        },
    )
}
