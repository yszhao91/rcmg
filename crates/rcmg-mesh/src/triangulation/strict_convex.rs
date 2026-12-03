//! 无孔强凸环的单周证书；不拥有耳切、输出容器或数值谓词实现。
use super::control::{PolygonWorkError, charge};
use super::{PlanarPolygonVertex, PolygonTriangulationError};

/// 原认证函数作为静态借用策略传入；生产唯一调用绑定原orientation。
/// 谓词拒绝表示本证书未知，回原核；工作Stopped必须立即原样传播。
pub(super) fn certify<T, E>(
    vertices: &[PlanarPolygonVertex<T>],
    work: &mut impl FnMut(usize) -> Result<(), E>,
    mut turn: impl FnMut([f64; 2], [f64; 2], [f64; 2]) -> Result<i8, PolygonTriangulationError>,
) -> Result<bool, PolygonWorkError<E>> {
    if vertices.len() < 3 {
        return Ok(false);
    }
    // 原orient2d合同覆盖任意有限f32三点；保持原辅助查询的数值可认证前提。
    for vertex in vertices {
        charge(work, 1)?;
        if !vertex
            .point
            .into_iter()
            .all(|value| value.is_finite() && f64::from(value as f32) == value)
        {
            return Ok(false);
        }
    }
    let mut minima = 0_u8;
    for index in 0..vertices.len() {
        let previous = vertices[(index + vertices.len() - 1) % vertices.len()].point;
        let point = vertices[index].point;
        let next = vertices[(index + 1) % vertices.len()].point;
        charge(work, 1)?;
        if !matches!(turn(previous, point, next), Ok(1)) {
            return Ok(false);
        }
        if less_xy(point, previous) && less_xy(point, next) {
            minima += 1;
            if minima > 1 {
                return Ok(false);
            }
        }
    }
    // 全正转只保局部曲率；唯一lex极小点另保单周双单调链，拒星形和重复绕周。
    Ok(minima == 1)
}

fn less_xy(left: [f64; 2], right: [f64; 2]) -> bool {
    left[0] < right[0] || (left[0] == right[0] && left[1] < right[1])
}

#[cfg(test)]
#[path = "strict_convex_tests.rs"]
mod tests;
