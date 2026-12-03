//! 原位置核的属性扩展；先预算，再沿其子面顺序生成离散材质和线性面角 UV。

mod contract;
mod refine;
#[cfg(test)]
mod tests;
mod validation;
pub use contract::*;

use super::{
    CatmullClarkLimits, CatmullClarkOptions, IndexedPolygonMesh, corner_count,
    subdivide_catmull_clark,
};
use CatmullClarkAttributeError as Error;

/// 与原核共用位置/拓扑，只增加 LINEAR_ALL 面角 UV 和离散材质继承。
///
/// 不提供平滑面角 UV、crease、自交认证或文档修改；失败不改变输入。
pub fn subdivide_catmull_clark_with_attributes(
    mesh: &IndexedPolygonMesh,
    attributes: &CatmullClarkAttributes,
    options: CatmullClarkOptions,
    limits: CatmullClarkLimits,
    attribute_limits: CatmullClarkAttributeLimits,
) -> Result<CatmullClarkAttributedResult, Error> {
    super::validate_input(mesh, options, limits)?;
    let corners = corner_count(&mesh.faces)?;
    validation::validate(mesh, attributes, corners, options, limits, attribute_limits)?;
    // 原核只执行一次；属性遍历不重新求值几何或另建邻接。
    let subdivision = subdivide_catmull_clark(mesh, options, limits)?;
    let mut current = None;
    let mut faces = mesh.faces.len();
    let mut input_corners = corners;
    for level in 0..options.iterations {
        let source = current.as_ref().unwrap_or(attributes);
        let next = refine::refine(source, faces, input_corners * 4, |face| {
            if level == 0 {
                mesh.faces[face].len()
            } else {
                4
            }
        })?;
        current = Some(next);
        faces = input_corners;
        input_corners *= 4;
    }
    Ok(CatmullClarkAttributedResult {
        subdivision,
        attributes: current.expect("原核已验证至少细分一轮"),
    })
}
